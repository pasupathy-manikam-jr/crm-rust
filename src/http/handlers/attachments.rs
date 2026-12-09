//! Files on a record, kept privately on the `local` disk under `attachments/<type>` and downloaded only through
//! here, by people who can see the record.

use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::{Rules, ValidatesRequest};

use crate::crm::{self, RecordType, rules};
use crate::i18n::tr;
use crate::models::{Attachment, User};

const DISK: &str = "local";

/// Office documents, PDFs, images, text and zip files up to 10 MB; anything executable is refused.
#[laravel::input]
pub struct NewAttachment {
    #[validate(required)]
    pub attachable_type: String,
    #[validate(required)]
    pub attachable_id: u64,
    #[validate(
        required,
        extensions(
            "pdf", "doc", "docx", "xls", "xlsx", "csv", "ppt", "pptx", "txt", "jpg", "jpeg", "png", "gif", "webp",
            "zip"
        ),
        max_kilobytes(10240)
    )]
    pub file: UploadedFile,
}

impl ValidatesRequest for NewAttachment {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = rules::user(request).await?;
        Ok(rules::reference(rules, "attachable_type", "attachable_id", &user))
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewAttachment>,
) -> laravel::Result<Redirect> {
    let name = input.file.client_name().to_owned();
    let mime_type = input
        .file
        .content_type()
        .or(input.file.client_content_type())
        .map(str::to_owned);
    let size = input.file.size();
    let path = input
        .file
        .store(format!("attachments/{}", input.attachable_type))
        .disk(DISK)
        .await?;
    create!(Attachment {
        attachable_type: input.attachable_type,
        attachable_id: input.attachable_id,
        name: name.as_str(),
        path,
        mime_type,
        size,
        user_id: user.id,
    })
    .await?;
    crm::toast("success", tr(":name uploaded.", &[("name", &name)]))?;

    Ok(Redirect::back())
}

pub async fn show(Authenticated(user): Authenticated<User>, attachment: Attachment) -> laravel::Result<FileResponse> {
    ensure_record_visible(&attachment, &user).await?;

    Ok(storage::disk(DISK)?.download(&attachment.path)?.name(&attachment.name))
}

/// Uploaders delete their own files, admins any.
pub async fn destroy(Authenticated(user): Authenticated<User>, attachment: Attachment) -> laravel::Result<Redirect> {
    ensure_record_visible(&attachment, &user).await?;
    laravel::abort_unless(attachment.user_id == Some(user.id) || user.can_manage_users(), 403)?;

    storage::disk(DISK)?.delete(&attachment.path).await?;
    let name = attachment.name.clone();
    attachment.delete().await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}

async fn ensure_record_visible(attachment: &Attachment, user: &User) -> laravel::Result<()> {
    let visible = match RecordType::parse(&attachment.attachable_type) {
        Some(kind) => kind.is_visible_to(attachment.attachable_id, user).await?,
        None => false,
    };
    laravel::abort_unless(visible, 404)
}
