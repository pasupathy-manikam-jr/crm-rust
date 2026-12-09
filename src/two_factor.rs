//! Fortify's two-factor authentication: TOTP (Google2FA defaults: SHA-1, 6 digits, 30 s, one step of drift) with
//! eight recovery codes. The secret and codes are stored as Fortify stores them, PHP-serialized strings encrypted
//! with the app key. Ported from cp4-rust.
use hmac::{Hmac, KeyInit, Mac};
use laravel::cache;
use laravel::crypt;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use sha1::Sha1;

use crate::models::User;

const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const STEP: i64 = 30;
const WINDOW: i64 = 1;
const RECOVERY_CODES: usize = 8;

/// Laravel's `encrypt()`, which serializes the value first: `s:<bytes>:"<value>";`.
pub fn encrypt(value: &str) -> laravel::Result<String> {
    crypt::encrypt_string(&format!("s:{}:\"{value}\";", value.len()))
}

/// Laravel's `decrypt()` of a serialized string.
pub fn decrypt(payload: &str) -> laravel::Result<String> {
    let serialized = crypt::decrypt_string(payload)?;
    serialized
        .strip_prefix("s:")
        .and_then(|rest| rest.split_once(":\""))
        .and_then(|(_, rest)| rest.strip_suffix("\";"))
        .map(str::to_owned)
        .ok_or_else(|| laravel::Error::msg("the two-factor value is not a serialized string"))
}

pub fn generate_secret() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the operating system provides random bytes");
    bytes
        .iter()
        .map(|byte| BASE32[usize::from(byte % 32)] as char)
        .collect()
}

/// Fortify's recovery code: `Str::random(10).'-'.Str::random(10)`.
fn recovery_code() -> String {
    format!("{}-{}", laravel::str::random(10), laravel::str::random(10))
}

fn fresh_recovery_codes() -> laravel::Result<String> {
    let codes: Vec<String> = (0..RECOVERY_CODES).map(|_| recovery_code()).collect();
    encrypt(&serde_json::to_string(&codes)?)
}

fn base32_decode(secret: &str) -> Vec<u8> {
    let mut bits = 0u32;
    let mut count = 0;
    let mut out = Vec::new();
    for c in secret.bytes().filter(|c| *c != b'=') {
        let Some(value) = BASE32.iter().position(|b| *b == c.to_ascii_uppercase()) else {
            continue;
        };
        bits = (bits << 5) | value as u32;
        count += 5;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    out
}

/// The 6-digit code for a 30-second step.
pub fn code_at(secret: &str, step: i64) -> String {
    let mut mac = Hmac::<Sha1>::new_from_slice(&base32_decode(secret)).expect("HMAC takes any key");
    mac.update(&step.to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let offset = usize::from(hash[19] & 0xf);
    let binary = u32::from_be_bytes([
        hash[offset] & 0x7f,
        hash[offset + 1],
        hash[offset + 2],
        hash[offset + 3],
    ]);
    format!("{:06}", binary % 1_000_000)
}

/// The code of the current step, as an authenticator app shows it now.
pub fn current_code(secret: &str) -> String {
    code_at(secret, laravel::now().timestamp().as_second() / STEP)
}

/// The step the code matches, one step either side of `now`, newer than `after`.
fn matching_step(secret: &str, code: &str, now: i64, after: Option<i64>) -> Option<i64> {
    let current = now / STEP;
    let first = after.map_or(current - WINDOW, |after| (current - WINDOW).max(after + 1));
    (first..=current + WINDOW).find(|step| code_at(secret, *step).as_bytes() == code.as_bytes())
}

/// Fortify's `verify`: a code is accepted once; its step is remembered for a minute so it can't be replayed.
pub async fn verify(user: &User, secret: &str, code: &str) -> laravel::Result<bool> {
    let key = format!("two-factor-codes:{}:{code}", user.id);
    let after: Option<i64> = cache::get(&key).await?;
    let Some(step) = matching_step(secret, code, laravel::now().timestamp().as_second(), after) else {
        return Ok(false);
    };
    cache::put(&key, step, 1.minutes()).await?;
    Ok(true)
}

pub fn secret(user: &User) -> laravel::Result<Option<String>> {
    user.two_factor_secret.as_deref().map(decrypt).transpose()
}

pub fn recovery_codes(user: &User) -> laravel::Result<Vec<String>> {
    match &user.two_factor_recovery_codes {
        Some(codes) => Ok(serde_json::from_str(&decrypt(codes)?)?),
        None => Ok(Vec::new()),
    }
}

/// Fortify `EnableTwoFactorAuthentication`: a new secret and codes, waiting for confirmation.
pub async fn enable(user: &mut User) -> laravel::Result<()> {
    if user.two_factor_secret.is_some() {
        return Ok(());
    }
    update!(user {
        two_factor_secret: encrypt(&generate_secret())?,
        two_factor_recovery_codes: fresh_recovery_codes()?,
    })
    .await
}

/// Fortify `ConfirmTwoFactorAuthentication`: false when the code doesn't match.
pub async fn confirm(user: &mut User, code: &str) -> laravel::Result<bool> {
    let Some(secret) = secret(user)? else {
        return Ok(false);
    };
    if code.is_empty() || !verify(user, &secret, code).await? {
        return Ok(false);
    }
    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;
    Ok(true)
}

pub async fn disable(user: &mut User) -> laravel::Result<()> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<String>,
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await
}

pub async fn regenerate_recovery_codes(user: &mut User) -> laravel::Result<()> {
    update!(user {
        two_factor_recovery_codes: fresh_recovery_codes()?
    })
    .await
}

/// Uses up a recovery code, replacing it with a new one. False when it isn't one of the user's codes.
pub async fn use_recovery_code(user: &mut User, code: &str) -> laravel::Result<bool> {
    let Some(stored) = &user.two_factor_recovery_codes else {
        return Ok(false);
    };
    let json = decrypt(stored)?;
    let codes: Vec<String> = serde_json::from_str(&json)?;
    if !codes
        .iter()
        .any(|known| constant_time_eq(known.as_bytes(), code.as_bytes()))
    {
        return Ok(false);
    }
    let replaced = encrypt(&json.replace(code, &recovery_code()))?;
    update!(user {
        two_factor_recovery_codes: replaced
    })
    .await?;
    Ok(true)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// Google2FA's `otpauth://` URL, with the app name as issuer and the email as account.
pub fn qr_url(email: &str, secret: &str) -> String {
    let company = laravel::config().app.name.clone();
    let encode = |text: &str| {
        form_urlencoded::byte_serialize(text.as_bytes())
            .collect::<String>()
            .replace('+', "%20")
    };
    format!(
        "otpauth://totp/{}:{}?secret={secret}&issuer={}&algorithm=SHA1&digits=6&period=30",
        encode(&company),
        encode(email),
        encode(&company)
    )
}

/// The QR code as an inline SVG, 192 px, dark grey on white, as Fortify draws it.
pub fn qr_svg(url: &str) -> laravel::Result<String> {
    let code = qrcode::QrCode::new(url.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(192, 192)
        .quiet_zone(false)
        .dark_color(qrcode::render::svg::Color("#2d3748"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();
    Ok(match svg.find("<svg") {
        Some(start) => svg[start..].to_owned(),
        None => svg,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_follow_rfc_6238_and_allow_one_step_of_drift() {
        // RFC 6238's SHA-1 vectors use the ASCII key "12345678901234567890", base32 below; 8 digits there, 6 here.
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        assert_eq!(code_at(secret, 59 / 30), "287082");
        assert_eq!(code_at(secret, 1_111_111_109 / 30), "081804");
        let now = 1_111_111_109;
        let code = code_at(secret, now / 30 - 1);
        assert_eq!(matching_step(secret, &code, now, None), Some(now / 30 - 1));
        assert_eq!(
            matching_step(secret, &code, now, Some(now / 30 - 1)),
            None,
            "a used code is refused"
        );
        assert_eq!(matching_step(secret, &code_at(secret, now / 30 - 2), now, None), None);
        assert_eq!(generate_secret().len(), 16);
        assert!(recovery_code().len() == 21 && recovery_code().as_bytes()[10] == b'-');
    }
}
