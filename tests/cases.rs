mod support;

use app::clock;
use app::models::{Holiday, SupportCase, Team, User};
use laravel::mail::{self, Message};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

/// Wall-clock times are in the business time zone, as PHP's APP_TIMEZONE was.
fn local(at: &str) -> Timestamp {
    clock::parse_local(at).expect("a valid local time")
}

/// Thursday 8 October 2026, 10:00 (PHP `SupportCasesTest::setUp`).
fn on_the_eighth(app: &Application) {
    app.travel_to(local("2026-10-08 10:00"));
}

async fn open_case(owner: &User, priority: &str, opened: Option<Timestamp>) -> laravel::Result<SupportCase> {
    create!(SupportCase {
        subject: "Tracker offline",
        priority,
        created_at: opened,
        owner_id: owner.id,
    })
    .await
}

#[laravel::test]
async fn a_case_is_numbered_and_its_sla_set_from_priority(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;

    app.post("/cases")
        .acting_as(&crew.rep)
        .form([
            ("subject", "Tracker offline"),
            ("account_id", account.id.to_string().as_str()),
            ("contact_id", "none"),
            ("priority", "urgent"),
            ("status", "open"),
            ("owner_id", crew.rep.id.to_string().as_str()),
        ])
        .await
        .assert_redirect();

    let mut case = SupportCase::query().first_or_fail().await?;
    assert_eq!(case.number, "C-2026-0001");
    assert_eq!(case.sla_due_at, local("2026-10-08 14:00"));

    // A new priority moves the due time, still counted from opening.
    app.travel(1.hours());
    update!(case { priority: "high" }).await?;
    assert_eq!(
        SupportCase::find_or_fail(case.id).await?.sla_due_at,
        local("2026-10-09 10:00")
    );

    let next = open_case(&crew.rep, "low", None).await?;
    assert_eq!(next.number, "C-2026-0002");
    Ok(())
}

#[laravel::test]
async fn resolving_stamps_the_time_and_reopening_clears_it(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let case = open_case(&crew.rep, "normal", None).await?;
    let url = format!("/cases/{}/status", case.id);

    app.patch(&url)
        .acting_as(&crew.rep)
        .form([("status", "resolved")])
        .await
        .assert_redirect();
    assert_eq!(
        SupportCase::find_or_fail(case.id).await?.resolved_at,
        Some(local("2026-10-08 10:00"))
    );

    app.patch(&url).acting_as(&crew.rep).form([("status", "open")]).await;
    assert_eq!(SupportCase::find_or_fail(case.id).await?.resolved_at, None);

    app.patch(&url)
        .acting_as(&crew.rep)
        .form([("status", "gone")])
        .await
        .assert_invalid(&["status"]);
    Ok(())
}

#[laravel::test]
async fn the_list_hides_resolved_cases_and_can_show_only_breached_ones(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let yesterday = local("2026-10-07 10:00");
    let late = open_case(&crew.rep, "urgent", Some(yesterday)).await?;
    let fine = open_case(&crew.rep, "low", None).await?;
    let mut resolved = open_case(&crew.rep, "normal", None).await?;
    update!(resolved { status: "resolved" }).await?;
    open_case(&crew.outsider, "urgent", Some(yesterday)).await?;

    app.get("/cases")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("cases/index")
        .equals("cases.data.0.id", late.id)
        .equals("cases.data.1.id", fine.id)
        .has_count("cases.data", 2)
        .equals("auth.breachedCases", 1)
        .equals("filters.status", "")
        .has_count("priorities", 4);

    app.get("/cases?status=breached")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .has_count("cases.data", 1)
        .equals("cases.data.0.id", late.id)
        .equals("filters.status", "breached");
    Ok(())
}

#[laravel::test]
async fn another_teams_case_is_not_found(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let case = open_case(&crew.outsider, "normal", None).await?;

    app.get(format!("/cases/{}", case.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    app.patch(format!("/cases/{}/status", case.id))
        .acting_as(&crew.rep)
        .form([("status", "resolved")])
        .await
        .assert_not_found();
    app.delete(format!("/cases/{}", case.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    assert_eq!(SupportCase::find_or_fail(case.id).await?.status, "open");
    Ok(())
}

#[laravel::test]
async fn the_case_page_shows_it_with_its_tabs(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let case = open_case(&crew.rep, "high", None).await?;

    app.get(format!("/cases/{}", case.id))
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .component("cases/show")
        .equals("supportCase.number", case.number.as_str())
        .equals("supportCase.owner.id", crew.rep.id)
        .has_count("statuses", 4)
        .has("history");
    Ok(())
}

#[laravel::test]
async fn breached_cases_are_escalated_once_to_the_owner_and_team_managers(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let crew = support::crew().await?;
    let south = Team::query().filter(Team::name.eq("South")).first_or_fail().await?;
    let mut other_manager = User::factory().manager().create().await?;
    update!(other_manager { team_id: south.id }).await?;
    let yesterday = local("2026-10-07 10:00");
    let late = open_case(&crew.rep, "urgent", Some(yesterday)).await?;
    let mut resolved = open_case(&crew.rep, "urgent", Some(yesterday)).await?;
    update!(resolved { status: "resolved" }).await?;
    open_case(&crew.rep, "urgent", None).await?;
    let mail = mail::fake();

    app.command("cases:escalate")
        .await
        .assert_successful()
        .assert_error_output_contains("Escalated 1 case(s).");
    app.command("cases:escalate")
        .await
        .assert_error_output_contains("Escalated 0 case(s).");

    assert_eq!(
        SupportCase::find_or_fail(late.id).await?.escalated_at,
        Some(local("2026-10-08 10:00"))
    );
    for user in [&crew.rep, &crew.manager] {
        mail.assert_sent_where::<Message>(|sent| {
            sent.has_to(&user.email)
                && sent.subject() == format!("SLA missed: {} Tracker offline", late.number)
                && sent
                    .text()
                    .is_some_and(|text| text.contains(&format!("/cases/{}", late.id)))
        });
    }
    mail.assert_sent_times::<Message>(2);
    Ok(())
}

#[laravel::test]
async fn an_accounts_page_lists_its_cases_and_new_case_links_prefill_it(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Teraju").await?;
    let mut on_account = open_case(&crew.rep, "normal", None).await?;
    update!(on_account { account_id: account.id }).await?;
    open_case(&crew.rep, "normal", None).await?;

    app.get(format!("/accounts/{}", account.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .has_count("account.support_cases", 1)
        .equals("account.support_cases.0.id", on_account.id);

    app.get(format!("/cases?new=1&account={}", account.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals("prefill.account_id", account.id)
        .equals("prefill.contact_id", serde_json::Value::Null);
    app.get("/cases")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals("prefill", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn the_sla_counts_working_hours_and_skips_weekends_and_holidays(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    create!(Holiday {
        date: date(2026, 10, 12),
        name: "Company day"
    })
    .await?;

    // Friday 16:00, high = one working day (9h): 2h Friday, Monday is a holiday, 7h Tuesday.
    app.travel_to(local("2026-10-09 16:00"));
    assert_eq!(
        open_case(&crew.rep, "high", None).await?.sla_due_at,
        local("2026-10-13 16:00")
    );

    // Opened Saturday night: the clock starts Tuesday 9:00 (Monday off).
    app.travel_to(local("2026-10-10 22:00"));
    assert_eq!(
        open_case(&crew.rep, "urgent", None).await?.sla_due_at,
        local("2026-10-13 13:00")
    );
    Ok(())
}

fn around_the_clock() -> Application {
    app::testing::configure()
        .with_env("CRM_SLA_BUSINESS_HOURS", "false")
        .create()
}

#[laravel::test(app = around_the_clock)]
async fn without_business_hours_every_hour_counts(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    app.travel_to(local("2026-10-10 22:00"));

    assert_eq!(
        open_case(&crew.rep, "normal", None).await?.sla_due_at,
        local("2026-10-13 22:00")
    );
    Ok(())
}
