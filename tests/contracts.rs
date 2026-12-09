mod support;

use app::clock;
use app::models::{Account, Activity, Contract, Deal, User};
use laravel::mail::{self, Message};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

fn local(at: &str) -> Timestamp {
    clock::parse_local(at).expect("a valid local time")
}

/// Thursday 8 October 2026, 10:00 (PHP `ContractsTest::setUp`).
fn on_the_eighth(app: &Application) {
    app.travel_to(local("2026-10-08 10:00"));
}

async fn contract(owner: &User, account: &Account, end_date: Date, status: &str) -> laravel::Result<Contract> {
    create!(Contract {
        name: "Fleet tracking subscription",
        account_id: account.id,
        status,
        start_date: date(2026, 1, 1),
        end_date,
        value: Decimal::from(5000),
        notice_days: 30_u16,
        owner_id: owner.id,
    })
    .await
}

#[laravel::test]
async fn a_contract_is_validated_and_saved(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let hidden = support::account(&crew.outsider, "Hidden").await?;
    let (account_id, hidden_id, owner) = (account.id.to_string(), hidden.id.to_string(), crew.rep.id.to_string());
    let form = |account: &str, end_date: &str| {
        vec![
            ("name".to_owned(), "Fleet subscription 2026".to_owned()),
            ("account_id".to_owned(), account.to_owned()),
            ("contact_id".to_owned(), "none".to_owned()),
            ("quote_id".to_owned(), "none".to_owned()),
            ("status".to_owned(), "active".to_owned()),
            ("start_date".to_owned(), "2026-01-01".to_owned()),
            ("end_date".to_owned(), end_date.to_owned()),
            ("value".to_owned(), "12000".to_owned()),
            ("notice_days".to_owned(), "45".to_owned()),
            ("owner_id".to_owned(), owner.clone()),
        ]
    };

    app.post("/contracts")
        .acting_as(&crew.rep)
        .form(form(&account_id, "2025-12-31"))
        .await
        .assert_invalid(&["end_date"]);
    app.post("/contracts")
        .acting_as(&crew.rep)
        .form(form(&hidden_id, "2026-12-31"))
        .await
        .assert_invalid_messages(&[("account_id", "Choose one of your accounts.")]);

    app.post("/contracts")
        .acting_as(&crew.rep)
        .form(form(&account_id, "2026-12-31"))
        .await
        .assert_redirect();
    let saved = Contract::query().first_or_fail().await?;
    assert_eq!(saved.end_date, date(2026, 12, 31));
    assert_eq!(saved.value.to_string(), "12000.00");
    assert_eq!(saved.notice_days, 45);
    assert_eq!(saved.quote_id, None);
    Ok(())
}

#[laravel::test]
async fn the_reminder_fires_once_inside_the_notice_window_and_ended_contracts_expire(
    app: Application,
) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let due = contract(&crew.rep, &account, date(2026, 10, 30), "active").await?;
    let later = contract(&crew.rep, &account, date(2026, 12, 31), "active").await?;
    let ended = contract(&crew.rep, &account, date(2026, 10, 1), "active").await?;
    contract(&crew.rep, &account, date(2026, 10, 20), "cancelled").await?;
    let mail = mail::fake();

    app.command("contracts:remind")
        .await
        .assert_successful()
        .assert_error_output_contains("Reminded 2, expired 1 contract(s).");
    app.command("contracts:remind")
        .await
        .assert_error_output_contains("Reminded 0, expired 0 contract(s).");

    mail.assert_sent_where::<Message>(|sent| {
        sent.has_to(&crew.rep.email)
            && sent.subject() == "Renewal due: Fleet tracking subscription"
            && sent.text().is_some_and(|text| {
                text.contains("with Teraju ends on 30 Oct 2026.") && text.contains(&format!("/contracts/{}", due.id))
            })
    });
    mail.assert_sent_times::<Message>(2);
    let task = Activity::query()
        .filter(Activity::regarding_type.eq("contract") & Activity::regarding_id.eq(due.id))
        .first_or_fail()
        .await?;
    assert_eq!(task.subject, "Renew Fleet tracking subscription");
    assert_eq!(task.due_at, Some(local("2026-10-23 09:00")));
    assert_eq!(Contract::find_or_fail(later.id).await?.reminded_at, None);
    assert_eq!(Contract::find_or_fail(ended.id).await?.status, "expired");

    // Moving the end date re-arms the reminder.
    let mut due = Contract::find_or_fail(due.id).await?;
    assert!(due.reminded_at.is_some());
    update!(due {
        end_date: date(2027, 10, 30)
    })
    .await?;
    assert_eq!(Contract::find_or_fail(due.id).await?.reminded_at, None);
    Ok(())
}

#[laravel::test]
async fn renewing_opens_a_deal_once(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    support::stage("Qualification", 1, 10, "open").await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let contract = contract(&crew.rep, &account, date(2026, 11, 30), "active").await?;
    let url = format!("/contracts/{}/renew", contract.id);

    let response = app.post(&url).acting_as(&crew.rep).await;
    let deal = Deal::query().first_or_fail().await?;
    response.assert_redirect_to(format!("/deals/{}", deal.id));
    assert_eq!(deal.name, "Renewal: Fleet tracking subscription");
    assert_eq!(deal.amount.to_string(), "5000.00");
    assert_eq!(deal.account_id, Some(account.id));
    assert_eq!(deal.expected_close_date, Some(date(2026, 11, 30)));
    let renewed = Contract::find_or_fail(contract.id).await?;
    assert_eq!(
        (renewed.status.as_str(), renewed.renewal_deal_id),
        ("renewed", Some(deal.id))
    );

    app.post(&url).acting_as(&crew.rep).await.assert_status(409);
    assert_eq!(Deal::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn another_teams_contract_is_not_found(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::stage("Qualification", 1, 10, "open").await?;
    let account = support::account(&crew.outsider, "Hidden").await?;
    let contract = contract(&crew.outsider, &account, date(2026, 11, 30), "active").await?;

    app.get(format!("/contracts/{}", contract.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    app.post(format!("/contracts/{}/renew", contract.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    assert_eq!(Deal::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn the_list_and_page_show_the_users_contracts(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let soon = contract(&crew.rep, &account, date(2026, 11, 30), "active").await?;
    contract(&crew.rep, &account, date(2027, 6, 30), "active").await?;
    let hidden = support::account(&crew.outsider, "Hidden").await?;
    contract(&crew.outsider, &hidden, date(2026, 11, 1), "active").await?;

    app.get("/contracts")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("contracts/index")
        .has_count("contracts.data", 2)
        .equals("contracts.data.0.id", soon.id)
        .equals("contracts.data.0.account.name", "Teraju")
        .has_count("statuses", 5);
    app.get("/contracts?status=expiring")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .has_count("contracts.data", 1)
        .equals("filters.status", "expiring");

    app.get(format!("/contracts/{}", soon.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("contracts/show")
        .equals("contract.account.name", "Teraju")
        .equals("contract.renewal_deal", serde_json::Value::Null)
        .has("history");
    Ok(())
}

fn seeded() -> Application {
    app::testing::configure().seed(app::seeders::database).create()
}

#[laravel::test(app = seeded)]
async fn the_demo_data_has_cases_and_contracts_for_each_login() -> laravel::Result<()> {
    use app::models::SupportCase;

    assert_eq!(SupportCase::query().count().await?, 12);
    assert_eq!(
        SupportCase::query()
            .filter(SupportCase::resolved_at.is_not_null())
            .count()
            .await?,
        3
    );
    assert_eq!(Contract::query().count().await?, 6);
    assert_eq!(
        Contract::query()
            .filter(Contract::due_for_renewal(clock::today()))
            .count()
            .await?,
        3
    );
    Ok(())
}
