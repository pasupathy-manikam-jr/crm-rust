//! PHP `WebFormSubmissionController`: the public endpoint a website's form posts to (`POST /f/{token}`). No login
//! and no CSRF token (it lives on another site, see `src/app.rs`); protected by the secret token, a honeypot field
//! and rate limiting.

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::crm::{RecordType, audit};
use crate::models::{Lead, Note, WebForm};

#[laravel::input]
#[validate(anyone)]
pub struct Submission {
    #[validate(required, max_length(255))]
    first_name: String,
    #[validate(required, max_length(255))]
    last_name: String,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(50))]
    phone: Option<String>,
    #[validate(max_length(255))]
    company: Option<String>,
    #[validate(max_length(255))]
    job_title: Option<String>,
    #[validate(max_length(5000))]
    message: Option<String>,
}

/// Bots fill every field; people never see this one.
#[laravel::input]
struct Honeypot {
    website_url: Option<String>,
}

pub async fn store(Params(token): Params<String>, request: Request) -> laravel::Result<Response> {
    let form = WebForm::query()
        .filter(WebForm::token.eq(&token) & WebForm::active.eq(true))
        .first_or_fail()
        .await?;

    let honeypot: Honeypot = request.parse()?;
    if honeypot.website_url.is_none() {
        let input: Submission = request.validate().await?;
        let lead = db::transaction(async |_| {
            let lead = create!(Lead {
                first_name: &input.first_name,
                last_name: &input.last_name,
                email: input.email.clone(),
                phone: input.phone.clone(),
                company: input.company.clone(),
                job_title: input.job_title.clone(),
                source: "website",
                status: "new",
                owner_id: form.owner_id,
            })
            .await?;
            if let Some(message) = &input.message {
                create!(Note {
                    notable_type: RecordType::Lead.alias(),
                    notable_id: lead.id,
                    body: format!("Message from “{}”:\n\n{message}", form.name),
                })
                .await?;
            }
            update!(WebForm::query().filter(WebForm::id.eq(form.id)) { submissions += 1 }).await?;
            Ok(lead)
        })
        .await?;
        audit::created(RecordType::Lead, &lead, None).await?;
    }

    Ok(done(&request, &form))
}

fn done(request: &Request, form: &WebForm) -> Response {
    if request.wants_json() {
        return Json(json!({ "ok": true })).into_response();
    }
    match &form.redirect_url {
        Some(url) => Redirect::to(url).into_response(),
        None => view("web-form-thanks", ()).into_response(),
    }
}
