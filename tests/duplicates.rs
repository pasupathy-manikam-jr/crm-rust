mod support;

use app::models::{Account, Activity, AuditLog, Contact, Deal, FieldDefinition, Lead, Note, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn account(owner: &User, name: &str, phone: Option<&str>) -> laravel::Result<Account> {
    let mut account = support::account(owner, name).await?;
    update!(account {
        phone: phone.map(str::to_owned)
    })
    .await?;
    Ok(account)
}

#[laravel::test]
async fn groups_records_sharing_a_name_email_or_phone_but_only_visible_ones(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    account(&crew.rep, "Teraju Logistics Sdn Bhd", None).await?;
    account(&crew.rep, "TERAJU LOGISTICS", None).await?;
    account(&crew.rep, "Kelana", Some("+60 3-2141 8890")).await?;
    account(&crew.rep, "Kelana Cold Chain", Some("03 2141 8890")).await?;
    account(&crew.rep, "Unrelated Co", None).await?;
    account(&crew.outsider, "Teraju Logistics Ltd", None).await?;

    let names = |group: Vec<Value>| -> Vec<String> {
        group
            .iter()
            .map(|row| row["name"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    app.get("/duplicates/accounts")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("duplicates/index")
        .equals("type", "accounts")
        .has_count("groups", 2)
        .satisfies("groups.0", |group: Vec<Value>| {
            names(group) == ["Teraju Logistics Sdn Bhd", "TERAJU LOGISTICS"]
        })
        .satisfies("groups.1", |group: Vec<Value>| {
            names(group) == ["Kelana", "Kelana Cold Chain"]
        })
        .equals("groups.0.0.owner.name", crew.rep.name.as_str())
        .has("groups.0.0.created_at")
        .missing("groups.0.0.owner_id");

    app.get("/duplicates/users")
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn merging_keeps_chosen_values_moves_everything_and_deletes_the_others(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let rep = &crew.rep;
    create!(FieldDefinition {
        entity: "account",
        key: "tier",
        label: "Tier",
        kind: "text",
        position: 1_u16
    })
    .await?;
    let keep = account(rep, "Teraju", None).await?;
    let mut dupe = account(rep, "Teraju Sdn Bhd", Some("03-1111 2222")).await?;
    update!(dupe {
        custom_fields: json!({ "tier": "Gold" })
    })
    .await?;
    let contact = support::contact(rep, "Zakaria", Some(dupe.id)).await?;
    let stage = support::stage("Proposal", 1, 50, "open").await?;
    let mut deal = support::deal(rep, &stage, "Fleet").await?;
    update!(deal { account_id: dupe.id }).await?;
    create!(Note {
        notable_type: "account",
        notable_id: dupe.id,
        body: "Met them",
        user_id: rep.id
    })
    .await?;
    create!(Activity {
        kind: "call",
        subject: "Call back",
        regarding_type: "account",
        regarding_id: dupe.id,
        owner_id: rep.id,
    })
    .await?;
    let (keep_id, dupe_id) = (keep.id.to_string(), dupe.id.to_string());

    app.post("/duplicates/accounts/merge")
        .acting_as(rep)
        .form([
            ("survivor_id", keep_id.as_str()),
            ("ids[]", keep_id.as_str()),
            ("ids[]", dupe_id.as_str()),
            ("values[name]", keep_id.as_str()),
            ("values[phone]", dupe_id.as_str()),
        ])
        .await
        .assert_redirect_to(format!("/accounts/{}", keep.id));

    let keep = Account::find_or_fail(keep.id).await?;
    assert_eq!(keep.name, "Teraju");
    assert_eq!(keep.phone.as_deref(), Some("03-1111 2222"));
    assert_eq!(keep.custom_fields, Some(json!({ "tier": "Gold" })));
    assert!(Account::find_or_fail(dupe.id).await?.deleted_at.is_some());
    assert_eq!(Contact::find_or_fail(contact.id).await?.account_id, Some(keep.id));
    assert_eq!(Deal::find_or_fail(deal.id).await?.account_id, Some(keep.id));
    assert_eq!(Note::query().filter(Note::notable_id.eq(keep.id)).count().await?, 1);
    assert_eq!(
        Activity::query()
            .filter(Activity::regarding_id.eq(keep.id))
            .count()
            .await?,
        1
    );
    let log = AuditLog::query()
        .filter(AuditLog::auditable_type.eq("account") & AuditLog::auditable_id.eq(keep.id))
        .order_by(AuditLog::id.desc())
        .first_or_fail()
        .await?;
    assert_eq!(log.event, "merged");
    assert_eq!(log.changes, Some(json!({ "Merged in": [null, "Teraju Sdn Bhd"] })));
    Ok(())
}

#[laravel::test]
async fn merges_need_visible_records_and_refuse_converted_leads(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mine = support::account(&crew.rep, "A").await?;
    let theirs = support::account(&crew.outsider, "B").await?;
    let (mine_id, theirs_id) = (mine.id.to_string(), theirs.id.to_string());

    app.post("/duplicates/accounts/merge")
        .acting_as(&crew.rep)
        .form([
            ("survivor_id", mine_id.as_str()),
            ("ids[]", mine_id.as_str()),
            ("ids[]", theirs_id.as_str()),
        ])
        .await
        .assert_invalid_messages(&[(
            "merge",
            "Choose two or more records you can see, including the one to keep.",
        )]);
    assert!(Account::find_or_fail(theirs.id).await?.deleted_at.is_none());

    let a = support::lead(&crew.rep, "Lim", "new").await?;
    let mut b = support::lead(&crew.rep, "Lim", "new").await?;
    update!(b {
        converted_at: laravel::now()
    })
    .await?;
    let (a_id, b_id) = (a.id.to_string(), b.id.to_string());
    app.post("/duplicates/leads/merge")
        .acting_as(&crew.rep)
        .form([
            ("survivor_id", a_id.as_str()),
            ("ids[]", a_id.as_str()),
            ("ids[]", b_id.as_str()),
        ])
        .await
        .assert_invalid_messages(&[("merge", "Converted leads can’t be merged.")]);
    assert!(Lead::find_or_fail(a.id).await?.deleted_at.is_none());
    Ok(())
}

#[laravel::test]
async fn contacts_list_the_visible_accounts_by_id(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;

    app.get("/duplicates/contacts")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals(&format!("accounts.{}", account.id), "Teraju")
        .equals(
            "fields",
            json!(["first_name", "last_name", "job_title", "email", "phone", "account_id"]),
        );
    Ok(())
}
