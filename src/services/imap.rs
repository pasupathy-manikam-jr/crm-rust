//! PHP `ImapInbox`: reads a mailbox over IMAP (`async-imap`, TLS by `rustls`). Messages are left unread on the
//! server. Tests swap in `ImapInbox::fake` so nothing reaches a real server.
//!
//! ponytail: password (app password) login only; add XOAUTH2 when Google sign-in is wanted.

use std::collections::VecDeque;
use std::fmt::Debug;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_imap::Client;
use futures_util::TryStreamExt;
use laravel::container::singleton;
use laravel::str;
use laravel::time::{Timestamp, ToSpan};
use mail_parser::MessageParser;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

use crate::models::Mailbox;

/// Most messages taken per run; the rest come next run.
pub const BATCH: usize = 50;

const TIMEOUT: Duration = Duration::from_secs(30);

/// One email as read from a mailbox, independent of the IMAP library.
#[derive(Debug, Clone)]
pub struct IncomingMessage {
    pub uid: u32,
    pub message_id: String,
    pub in_reply_to: Option<String>,
    pub references: Option<String>,
    pub from_email: String,
    pub from_name: Option<String>,
    pub subject: Option<String>,
    pub body: String,
    pub received_at: Timestamp,
    pub attachments: Vec<IncomingAttachment>,
}

#[derive(Debug, Clone)]
pub struct IncomingAttachment {
    pub name: String,
    pub mime: Option<String>,
    pub content: Vec<u8>,
}

/// What each successive `fetch` of a fake reads; the last batch repeats.
type Batches = Mutex<VecDeque<Result<Vec<IncomingMessage>, String>>>;

pub struct ImapInbox {
    fake: Option<Batches>,
}

#[singleton]
async fn imap_inbox() -> laravel::Result<ImapInbox> {
    Ok(ImapInbox { fake: None })
}

impl ImapInbox {
    pub fn fake(batches: impl IntoIterator<Item = Result<Vec<IncomingMessage>, String>>) -> Self {
        Self {
            fake: Some(Mutex::new(batches.into_iter().collect())),
        }
    }

    /// Connect and open the folder; fails with the server's reason.
    pub async fn test(&self, mailbox: &Mailbox) -> laravel::Result<()> {
        if self.fake.is_some() {
            return Ok(());
        }
        let mut session = open(mailbox).await?;
        let _ = session.logout().await;
        Ok(())
    }

    /// Messages newer than the mailbox's last UID, oldest first. The very first run only looks at the last day, so
    /// connecting a mailbox doesn't import years of mail.
    pub async fn fetch(&self, mailbox: &Mailbox) -> laravel::Result<Vec<IncomingMessage>> {
        if let Some(batches) = &self.fake {
            let mut batches = batches.lock().map_err(|_| laravel::Error::msg("poisoned"))?;
            let batch = if batches.len() > 1 {
                batches.pop_front()
            } else {
                batches.front().cloned()
            };
            return batch.unwrap_or(Ok(Vec::new())).map_err(laravel::Error::msg);
        }

        tokio::time::timeout(4 * TIMEOUT, read(mailbox))
            .await
            .map_err(|_| failed("no answer from the server in time"))?
    }
}

async fn read(mailbox: &Mailbox) -> laravel::Result<Vec<IncomingMessage>> {
    let mut session = open(mailbox).await?;
    let query = match mailbox.last_uid {
        Some(uid) => format!("UID {}:*", uid + 1),
        None => {
            let since = laravel::now().checked_sub(1.day())?;
            format!("SINCE {}", since.strftime("%-d-%b-%Y"))
        }
    };
    let mut uids: Vec<u32> = session
        .uid_search(&query)
        .await
        .map_err(failed)?
        .into_iter()
        // `n:*` always matches the newest message, even below n...
        .filter(|uid| mailbox.last_uid.is_none_or(|last| u64::from(*uid) > last))
        .collect();
    uids.sort_unstable();
    uids.truncate(BATCH);

    let mut messages = Vec::new();
    if !uids.is_empty() {
        let set = uids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let fetches: Vec<_> = session
            .uid_fetch(&set, "(UID BODY.PEEK[])")
            .await
            .map_err(failed)?
            .try_collect()
            .await
            .map_err(failed)?;
        for fetch in &fetches {
            if let (Some(uid), Some(body)) = (fetch.uid, fetch.body()) {
                messages.push(incoming(uid, body));
            }
        }
        messages.sort_by_key(|message| message.uid);
    }
    let _ = session.logout().await;

    Ok(messages)
}

type Session = async_imap::Session<Box<dyn Stream>>;

trait Stream: AsyncRead + AsyncWrite + Unpin + Send + Debug {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send + Debug> Stream for T {}

/// Connect (`ssl`: TLS from the start, `tls`: STARTTLS, `none`: plain), sign in and open the folder read-only.
async fn open(mailbox: &Mailbox) -> laravel::Result<Session> {
    tokio::time::timeout(TIMEOUT, connect(mailbox))
        .await
        .map_err(|_| failed(format!("no answer within {} seconds", TIMEOUT.as_secs())))?
}

async fn connect(mailbox: &Mailbox) -> laravel::Result<Session> {
    let tcp = TcpStream::connect((mailbox.host.as_str(), mailbox.port))
        .await
        .map_err(failed)?;
    let stream: Box<dyn Stream> = match mailbox.encryption.as_str() {
        "ssl" => Box::new(tls(&mailbox.host, Box::new(tcp)).await?),
        _ => Box::new(tcp),
    };
    let mut client = Client::new(stream);
    client
        .read_response()
        .await
        .map_err(failed)?
        .ok_or_else(|| failed("the server closed the connection without a greeting"))?;
    if mailbox.encryption == "tls" {
        client
            .run_command_and_check_ok("STARTTLS", None)
            .await
            .map_err(failed)?;
        client = Client::new(Box::new(tls(&mailbox.host, client.into_inner()).await?));
    }

    let mut session = client
        .login(&mailbox.username, mailbox.password.as_str())
        .await
        .map_err(|(error, _)| failed(error))?;
    session
        .examine(&mailbox.folder)
        .await
        .map_err(|_| failed(format!("Folder “{}” not found.", mailbox.folder)))?;
    Ok(session)
}

/// TLS checked against the Mozilla roots that ship in the binary, so it doesn't depend on the server's CA files.
async fn tls(host: &str, stream: Box<dyn Stream>) -> laravel::Result<TlsStream<Box<dyn Stream>>> {
    let roots = RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let config = ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = ServerName::try_from(host.to_owned()).map_err(failed)?;
    TlsConnector::from(Arc::new(config))
        .connect(name, stream)
        .await
        .map_err(|error| failed(format!("TLS failed: {error}")))
}

fn failed(error: impl ToString) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

/// PHP `ImapInbox::toIncoming`: a missing Message-ID gets a made-up one, the body is the text part or the HTML's
/// text, and a missing date is now.
fn incoming(uid: u32, raw: &[u8]) -> IncomingMessage {
    let fallback_id = || format!("uid-{uid}@{}", str::random(8));
    let Some(message) = MessageParser::default().parse(raw) else {
        return IncomingMessage {
            uid,
            message_id: fallback_id(),
            in_reply_to: None,
            references: None,
            from_email: String::new(),
            from_name: None,
            subject: None,
            body: String::new(),
            received_at: laravel::now().timestamp(),
            attachments: Vec::new(),
        };
    };
    let from = message.from().and_then(|from| from.first());
    let ids = |list: Option<mail_parser::TextList<'_>>| {
        list.map(|list| {
            list.iter()
                .map(|id| format!("<{}>", id.trim_matches(['<', '>', ' '])))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|ids| !ids.is_empty())
    };
    let attachments = message
        .attachments()
        .map(|part| IncomingAttachment {
            name: part
                .attachment_name()
                .filter(|name| !name.is_empty())
                .unwrap_or("attachment")
                .to_owned(),
            mime: part.content_type().map(|kind| match kind.subtype() {
                Some(subtype) => format!("{}/{subtype}", kind.ctype()),
                None => kind.ctype().to_owned(),
            }),
            content: part.decoded().into_owned(),
        })
        .collect();

    IncomingMessage {
        uid,
        message_id: message
            .message_id()
            .map(|id| id.trim_matches(['<', '>', ' ']).to_owned())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(fallback_id),
        in_reply_to: message
            .in_reply_to()
            .and_then(|ids| ids.first().map(|id| id.trim_matches(['<', '>', ' ']).to_owned()))
            .filter(|id| !id.is_empty()),
        references: ids(message.references()),
        from_email: from.and_then(|from| from.address()).unwrap_or_default().to_lowercase(),
        from_name: from
            .and_then(|from| from.name())
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        subject: message
            .subject()
            .filter(|subject| !subject.is_empty())
            .map(str::to_owned),
        body: message
            .body_text(0)
            .map(|text| text.trim().to_owned())
            .unwrap_or_default(),
        received_at: message
            .date()
            .and_then(|date| Timestamp::from_second(date.to_timestamp()).ok())
            .unwrap_or_else(|| laravel::now().timestamp()),
        attachments,
    }
}

#[cfg(test)]
mod tests {
    use super::incoming;

    #[test]
    fn a_raw_email_is_read() {
        let raw = concat!(
            "Message-ID: <m6@acme.test>\r\n",
            "In-Reply-To: <m5@acme.test>\r\n",
            "References: <m4@acme.test> <m5@acme.test>\r\n",
            "From: Aina <Aina@Acme.test>\r\n",
            "Subject: Re: Tracker offline\r\n",
            "Date: Thu, 08 Oct 2026 10:00:00 +0800\r\n",
            "Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n",
            "--b\r\nContent-Type: text/html\r\n\r\n<p>Still <b>down</b>.</p>\r\n",
            "--b\r\nContent-Type: image/jpeg; name=\"photo.jpg\"\r\nContent-Disposition: attachment; filename=\"photo.jpg\"\r\n",
            "Content-Transfer-Encoding: base64\r\n\r\nanBlZy1ieXRlcw==\r\n--b--\r\n",
        );

        let message = incoming(6, raw.as_bytes());

        assert_eq!(message.message_id, "m6@acme.test");
        assert_eq!(message.in_reply_to.as_deref(), Some("m5@acme.test"));
        assert_eq!(message.references.as_deref(), Some("<m4@acme.test> <m5@acme.test>"));
        assert_eq!(message.from_email, "aina@acme.test");
        assert_eq!(message.from_name.as_deref(), Some("Aina"));
        assert_eq!(message.subject.as_deref(), Some("Re: Tracker offline"));
        assert_eq!(message.body, "Still down.");
        assert_eq!(message.received_at.to_string(), "2026-10-08T02:00:00Z");
        assert_eq!(message.attachments.len(), 1);
        assert_eq!(message.attachments[0].name, "photo.jpg");
        assert_eq!(message.attachments[0].mime.as_deref(), Some("image/jpeg"));
        assert_eq!(message.attachments[0].content, b"jpeg-bytes");
    }
}
