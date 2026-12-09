//! PHP `WebFormController` (`can:manage-catalog`): website lead forms. Submissions arrive at
//! `web_form_submissions::store`.

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use serde_json::Value;

use crate::crm::{self, options::person};
use crate::http::handlers::web_form_submissions;
use crate::i18n::tr;
use crate::models::{User, WebForm};

#[laravel::input]
#[validate(authenticated)]
pub struct WebFormForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, exists(User::id), label = "lead owner")]
    owner_id: u64,
    #[validate(url, max_length(255), label = "thank-you page")]
    redirect_url: Option<String>,
    active: Option<String>,
}

impl WebFormForm {
    fn is_active(&self) -> bool {
        self.active.as_deref().unwrap_or("active") == "active"
    }
}

pub async fn index() -> laravel::Result<Page> {
    let mut forms = Vec::new();
    for form in WebForm::query()
        .with(WebForm::owner)
        .order_by(WebForm::name)
        .get()
        .await?
    {
        let submit_url = route!(web_form_submissions::store, &form.token)?;
        let mut row = crm::to_json(&form, [("owner", person(form.owner.try_loaded()))]);
        if let Some(object) = row.as_object_mut() {
            object.remove("token");
            object.insert("submit_url".to_owned(), Value::String(submit_url));
        }
        forms.push(row);
    }
    let owners: Vec<Value> = User::query()
        .order_by(User::name)
        .get()
        .await?
        .iter()
        .map(|user| serde_json::json!({ "value": user.id.to_string(), "label": user.name }))
        .collect();

    Ok(inertia::render(
        "web-forms/index",
        props! { forms => forms, owners => owners },
    ))
}

pub async fn store(Valid(input): Valid<WebFormForm>) -> laravel::Result<Redirect> {
    let form = create!(WebForm {
        name: &input.name,
        token: str::random(40),
        owner_id: input.owner_id,
        redirect_url: input.redirect_url.clone(),
        active: input.is_active(),
    })
    .await?;
    crm::toast(
        "success",
        tr(
            ":name created. Copy its embed code onto your website.",
            &[("name", &form.name)],
        ),
    )?;

    Ok(Redirect::back())
}

pub async fn update(mut web_form: WebForm, Valid(input): Valid<WebFormForm>) -> laravel::Result<Redirect> {
    update!(web_form {
        name: &input.name,
        owner_id: input.owner_id,
        redirect_url: input.redirect_url.clone(),
        active: input.is_active(),
    })
    .await?;
    crm::toast("success", tr(":name updated.", &[("name", &web_form.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(web_form: WebForm) -> laravel::Result<Redirect> {
    let name = web_form.name.clone();
    web_form.delete().await?;
    crm::toast(
        "success",
        tr(":name deleted. Its embed code no longer works.", &[("name", &name)]),
    )?;

    Ok(Redirect::back())
}
