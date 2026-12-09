mod support;

use app::models::{Attachment, Note, User};
use laravel::http::client::Attachment as Upload;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn note(author: &User, account_id: u64) -> laravel::Result<Note> {
    create!(Note {
        notable_type: "account",
        notable_id: account_id,
        body: "Call back",
        user_id: author.id
    })
    .await
}

#[laravel::test]
async fn a_note_is_added_to_a_visible_record_and_shown_on_its_page(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let id = account.id.to_string();

    app.post("/notes")
        .acting_as(&crew.rep)
        .from(&format!("/accounts/{id}"))
        .form([
            ("notable_type", "account"),
            ("notable_id", id.as_str()),
            ("body", "Budget approved."),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.get(format!("/accounts/{id}"))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .has_count("notes", 1)
        .equals("notes.0.body", "Budget approved.")
        .equals("notes.0.author.name", crew.rep.name.as_str());
    Ok(())
}

#[laravel::test]
async fn notes_cannot_be_added_to_or_deleted_from_records_out_of_view(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;

    app.post("/notes")
        .acting_as(&crew.outsider)
        .form([
            ("notable_type", "account"),
            ("notable_id", account.id.to_string().as_str()),
            ("body", "x"),
        ])
        .await
        .assert_invalid_messages(&[("notable_id", "Choose a record you can see.")]);

    let note = note(&crew.rep, account.id).await?;
    app.delete(format!("/notes/{}", note.id))
        .acting_as(&crew.outsider)
        .await
        .assert_not_found();
    app.assert_model_exists(&note).await;
    Ok(())
}

#[laravel::test]
async fn only_the_author_or_an_admin_deletes_a_note(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let note = note(&crew.rep, account.id).await?;

    app.delete(format!("/notes/{}", note.id))
        .acting_as(&crew.manager)
        .await
        .assert_forbidden();
    app.delete(format!("/notes/{}", note.id))
        .acting_as(&crew.admin)
        .await
        .assert_redirect();
    app.assert_model_missing(&note).await;
    Ok(())
}

#[laravel::test]
async fn files_upload_privately_download_only_for_people_who_see_the_record(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;

    app.post("/attachments")
        .acting_as(&crew.rep)
        .from(&format!("/accounts/{}", account.id))
        .attach("file", Upload::fake("quote.pdf", 120))
        .form([
            ("attachable_type", "account"),
            ("attachable_id", account.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_back_without_errors();

    let file = Attachment::query().first_or_fail().await?;
    assert_eq!(file.name, "quote.pdf");
    assert!(file.path.starts_with("attachments/account/"));
    disk.assert_exists(&file.path).await;

    app.get(format!("/attachments/{}", file.id))
        .acting_as(&crew.manager)
        .await
        .assert_ok()
        .assert_download("quote.pdf");
    app.get(format!("/attachments/{}", file.id))
        .acting_as(&crew.outsider)
        .await
        .assert_not_found();
    app.delete(format!("/attachments/{}", file.id))
        .acting_as(&crew.manager)
        .await
        .assert_forbidden();

    app.delete(format!("/attachments/{}", file.id))
        .acting_as(&crew.rep)
        .await
        .assert_redirect();
    disk.assert_missing(&file.path).await;
    app.assert_model_missing(&file).await;
    Ok(())
}

#[laravel::test]
async fn executables_and_oversized_files_are_refused(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let id = account.id.to_string();

    for upload in [Upload::fake("setup.exe", 10), Upload::fake("big.pdf", 11 * 1024)] {
        app.post("/attachments")
            .acting_as(&crew.rep)
            .attach("file", upload)
            .form([("attachable_type", "account"), ("attachable_id", id.as_str())])
            .await
            .assert_invalid(&["file"]);
    }
    app.assert_database_count("attachments", 0).await;
    Ok(())
}

#[laravel::test]
async fn history_records_who_changed_what_with_names_for_linked_records(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let owner = crew.rep.id.to_string();
    app.post("/accounts")
        .acting_as(&crew.rep)
        .form([("name", "Teraju"), ("owner_id", owner.as_str())])
        .await
        .assert_redirect();
    let account = app::models::Account::query().first_or_fail().await?;

    let manager = crew.manager.id.to_string();
    app.put(format!("/accounts/{}", account.id))
        .acting_as(&crew.manager)
        .form([("name", "Teraju Logistics"), ("owner_id", manager.as_str())])
        .await
        .assert_valid(&["name", "owner_id"]);

    let (rep, manager) = (crew.rep.name.clone(), crew.manager.name.clone());
    app.get(format!("/accounts/{}", account.id))
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .equals("history.0.event", "updated")
        .equals("history.0.user", manager.as_str())
        .satisfies("history.0.changes", |changes: Vec<Value>| {
            let has = |field: &str, from: &str, to: &str| {
                changes
                    .iter()
                    .any(|change| change["field"] == field && change["from"] == from && change["to"] == to)
            };
            has("Name", "Teraju", "Teraju Logistics") && has("Owner", &rep, &manager)
        })
        .equals("history.1.event", "created");
    Ok(())
}
