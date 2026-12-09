mod support;

use app::models::{Account, Contact, FieldDefinition, Lead};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

fn csv(content: &str) -> Attachment {
    Attachment::from_data(content.as_bytes().to_vec(), "import.csv")
}

#[laravel::test]
async fn export_downloads_only_visible_records_with_the_list_filters(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut aina = support::lead(&crew.rep, "Zakaria", "qualified").await?;
    update!(aina { first_name: "Aina" }).await?;
    support::lead(&crew.rep, "Lim", "new").await?;
    support::lead(&crew.outsider, "Hidden", "qualified").await?;

    let response = app.get("/export/leads?status=qualified").acting_as(&crew.rep).await;
    response
        .assert_ok()
        .assert_download(&format!("leads-{}.csv", app::clock::today()));
    let text = response.text();
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("\"First name\",\"Last name\""));
    assert!(lines[1].starts_with("Aina,Zakaria,Teraju,,,,,qualified,"));
    Ok(())
}

#[laravel::test]
async fn import_maps_columns_skips_bad_rows_and_owns_records(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/import/accounts")
        .acting_as(&crew.rep)
        .from("/accounts")
        .attach(
            "file",
            csv("Organisation,Mail,Junk\nTeraju Logistics,ops@teraju.example,x\n,missing@name.example,y\nHyatt Group,not-an-email,z\n"),
        )
        .form([("map[name]", "0"), ("map[email]", "1"), ("map[website]", "")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.message", "1 imported, 2 skipped.")
        .flash("importSkipped.0", "Row 3: The name field is required.")
        .flash("importSkipped.1", "Row 4: The email field must be a valid email address.");

    let accounts = Account::query().get().await?;
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].name, "Teraju Logistics");
    assert_eq!(accounts[0].email.as_deref(), Some("ops@teraju.example"));
    assert_eq!(accounts[0].owner_id, crew.rep.id);
    Ok(())
}

#[laravel::test]
async fn contacts_link_to_visible_accounts_by_name(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mine = support::account(&crew.rep, "Teraju").await?;
    support::account(&crew.outsider, "Secret Co").await?;

    app.post("/import/contacts")
        .acting_as(&crew.rep)
        .attach(
            "file",
            csv("first,last,company\nAina,Zakaria,teraju\nBen,Lim,Secret Co\n"),
        )
        .form([("map[first_name]", "0"), ("map[last_name]", "1"), ("map[account]", "2")])
        .await
        .assert_redirect();

    let aina = Contact::query()
        .filter(Contact::first_name.eq("Aina"))
        .first_or_fail()
        .await?;
    let ben = Contact::query()
        .filter(Contact::first_name.eq("Ben"))
        .first_or_fail()
        .await?;
    assert_eq!(aina.account_id, Some(mine.id));
    assert_eq!(ben.account_id, None);
    Ok(())
}

#[laravel::test]
async fn import_requires_a_column_for_every_required_field_and_a_csv_file(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/import/leads")
        .acting_as(&crew.rep)
        .attach("file", csv("a,b\n1,2\n"))
        .form([("map[first_name]", "0")])
        .await
        .assert_invalid_messages(&[("map", "Choose a column for: Last name.")]);

    app.post("/import/leads")
        .acting_as(&crew.rep)
        .attach("file", Attachment::fake("x.exe", 1))
        .form([("map[first_name]", "0"), ("map[last_name]", "1")])
        .await
        .assert_invalid_messages(&[("file", "Choose a .csv file.")]);

    app.assert_database_count("leads", 0).await;
    Ok(())
}

#[laravel::test]
async fn imported_leads_cannot_be_marked_converted(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/import/leads")
        .acting_as(&crew.rep)
        .attach("file", csv("f,l,s\nA,B,Converted\nC,D,Qualified\n"))
        .form([("map[first_name]", "0"), ("map[last_name]", "1"), ("map[status]", "2")])
        .await
        .assert_redirect();

    let statuses: Vec<String> = Lead::query().pluck(Lead::status).await?;
    assert_eq!(statuses, ["qualified"]);
    Ok(())
}

#[laravel::test]
async fn yes_no_custom_fields_round_trip(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    create!(FieldDefinition {
        entity: "account",
        key: "vip",
        label: "VIP",
        kind: "checkbox",
        position: 1_u16
    })
    .await?;

    app.post("/import/accounts")
        .acting_as(&crew.rep)
        .attach("file", csv("name,vip\nTeraju,Yes\n"))
        .form([("map[name]", "0"), ("map[custom:vip]", "1")])
        .await
        .assert_redirect();

    let account = Account::query().first_or_fail().await?;
    assert_eq!(account.custom_fields, Some(json!({ "vip": true })));
    let response = app.get("/export/accounts").acting_as(&crew.rep).await;
    assert!(
        response
            .text()
            .lines()
            .nth(1)
            .is_some_and(|line| line.starts_with("Teraju,,,,,,,Yes,"))
    );
    Ok(())
}

#[laravel::test]
async fn unknown_types_are_not_routed(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.get("/export/users").acting_as(&crew.rep).await.assert_not_found();
    app.post("/import/deals").acting_as(&crew.rep).await.assert_not_found();
    Ok(())
}
