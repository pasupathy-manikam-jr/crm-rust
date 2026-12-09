mod support;

use app::clock;
use app::models::{Activity, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Wall-clock times are in the business time zone, as PHP's APP_TIMEZONE was.
fn local(at: &str) -> laravel::time::Timestamp {
    clock::parse_local(at).expect("a valid local time")
}

async fn activity(owner: &User, due: Option<&str>, done: Option<&str>) -> laravel::Result<Activity> {
    create!(Activity {
        kind: "task",
        subject: "Follow up",
        due_at: due.map(local),
        done_at: done.map(local),
        owner_id: owner.id,
    })
    .await
}

fn on_the_seventh(app: &Application) {
    app.travel_to(local("2026-10-07 10:00"));
}

#[laravel::test]
async fn tabs_sort_my_activities_into_overdue_today_upcoming_no_date_and_done(app: Application) -> laravel::Result<()> {
    on_the_seventh(&app);
    let crew = support::crew().await?;
    activity(&crew.rep, Some("2026-10-05 09:00"), None).await?;
    activity(&crew.rep, Some("2026-10-07 16:00"), None).await?;
    activity(&crew.rep, Some("2026-10-07 08:00"), None).await?;
    activity(&crew.rep, Some("2026-10-09 09:00"), None).await?;
    activity(&crew.rep, None, None).await?;
    activity(&crew.rep, Some("2026-10-01 09:00"), Some("2026-10-02 09:00")).await?;
    activity(&crew.manager, Some("2026-10-07 11:00"), None).await?;

    app.get("/activities")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("activities/index")
        .equals("filters.tab", "today")
        .equals("filters.owner", "")
        .has_count("activities.data", 2)
        .equals(
            "counts",
            serde_json::json!({ "overdue": 1, "today": 2, "upcoming": 1, "unscheduled": 1, "done": 1 }),
        );
    Ok(())
}

#[laravel::test]
async fn a_manager_can_see_the_teams_activities_but_not_other_teams(app: Application) -> laravel::Result<()> {
    on_the_seventh(&app);
    let crew = support::crew().await?;
    activity(&crew.manager, Some("2026-10-07 11:00"), None).await?;
    activity(&crew.rep, Some("2026-10-07 12:00"), None).await?;
    activity(&crew.outsider, Some("2026-10-07 13:00"), None).await?;

    app.get("/activities?owner=everyone")
        .acting_as(&crew.manager)
        .await
        .assert_inertia()
        .equals("counts.today", 2)
        .equals("filters.owner", "everyone");
    Ok(())
}

#[laravel::test]
async fn ticking_an_activity_marks_it_done_and_ticking_again_reopens_it(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let task = activity(&crew.rep, Some("2026-10-07 16:00"), None).await?;
    let url = format!("/activities/{}/done", task.id);

    app.patch(&url).acting_as(&crew.rep).await.assert_redirect();
    assert!(Activity::find_or_fail(task.id).await?.done_at.is_some());
    app.patch(&url).acting_as(&crew.rep).await.assert_redirect();
    assert!(Activity::find_or_fail(task.id).await?.done_at.is_none());

    app.patch(&url).acting_as(&crew.outsider).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn logging_against_a_record_requires_one_the_user_can_see(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mine = support::account(&crew.rep, "Mine").await?;
    let hidden = support::account(&crew.outsider, "Hidden").await?;
    let owner = crew.rep.id.to_string();
    let log = |regarding_type: &'static str, regarding_id: String| {
        app.post("/activities").acting_as(&crew.rep).form([
            ("type", "call".to_owned()),
            ("subject", "Discovery call".to_owned()),
            ("owner_id", owner.clone()),
            ("regarding_type", regarding_type.to_owned()),
            ("regarding_id", regarding_id),
        ])
    };

    log("account", hidden.id.to_string())
        .await
        .assert_invalid_messages(&[("regarding_id", "Choose a record you can see.")]);
    log("invoice", "1".to_owned()).await.assert_invalid(&["regarding_type"]);
    log("account", mine.id.to_string())
        .await
        .assert_valid(&["regarding_id", "regarding_type"]);

    let logged = Activity::query()
        .filter(Activity::regarding_id.eq(mine.id))
        .get()
        .await?;
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].regarding_type.as_deref(), Some("account"));
    Ok(())
}

#[laravel::test]
async fn a_record_page_lists_its_activities(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    create!(Activity {
        kind: "meeting",
        subject: "Site visit",
        regarding_type: "account",
        regarding_id: account.id,
        owner_id: crew.rep.id,
    })
    .await?;

    app.get(format!("/accounts/{}", account.id))
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .has_count("activities", 1)
        .equals("activities.0.subject", "Site visit")
        .has_count("activityTypes", 4);
    Ok(())
}

#[laravel::test]
async fn the_calendar_shows_whole_weeks_of_the_month_for_the_chosen_owner(app: Application) -> laravel::Result<()> {
    on_the_seventh(&app);
    let crew = support::crew().await?;
    // October 2026 runs Thursday 1st to Saturday 31st, so the grid is Mon 28 Sep to Sun 1 Nov.
    let edge = activity(&crew.rep, Some("2026-09-28 09:00"), None).await?;
    let mid = activity(&crew.rep, Some("2026-10-15 14:00"), None).await?;
    activity(&crew.rep, Some("2026-11-02 09:00"), None).await?;
    activity(&crew.rep, None, None).await?;
    let managers = activity(&crew.manager, Some("2026-10-15 09:00"), None).await?;

    let ids = async |url: &str, user: &User| {
        let mut ids = Vec::new();
        app.get(url)
            .acting_as(user)
            .await
            .assert_inertia()
            .component("activities/calendar")
            .satisfies("activities", |rows: Vec<Value>| {
                ids = rows.iter().filter_map(|row| row["id"].as_u64()).collect();
                true
            });
        ids
    };

    assert_eq!(
        ids("/activities/calendar?month=2026-10", &crew.rep).await,
        [edge.id, mid.id]
    );
    assert_eq!(
        ids("/activities/calendar?month=2026-10&owner=everyone", &crew.manager).await,
        [edge.id, managers.id, mid.id],
    );
    assert!(
        ids("/activities/calendar?month=2026-10&owner=everyone", &crew.outsider)
            .await
            .is_empty()
    );
    assert_eq!(
        ids("/activities/calendar?month=2026-13", &crew.rep).await,
        [edge.id, mid.id]
    );
    Ok(())
}

#[laravel::test]
async fn rescheduling_moves_the_day_and_keeps_the_time(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let timed = activity(&crew.rep, Some("2026-10-15 14:30"), None).await?;
    let untimed = activity(&crew.rep, None, None).await?;

    app.patch(format!("/activities/{}/reschedule", timed.id))
        .acting_as(&crew.rep)
        .form([("date", "2026-10-20")])
        .await
        .assert_redirect();
    app.patch(format!("/activities/{}/reschedule", untimed.id))
        .acting_as(&crew.rep)
        .form([("date", "2026-10-21")])
        .await
        .assert_redirect();
    app.patch(format!("/activities/{}/reschedule", timed.id))
        .acting_as(&crew.rep)
        .form([("date", "tomorrow")])
        .await
        .assert_invalid(&["date"]);

    assert_eq!(
        Activity::find_or_fail(timed.id).await?.due_at,
        Some(local("2026-10-20 14:30"))
    );
    assert_eq!(
        Activity::find_or_fail(untimed.id).await?.due_at,
        Some(local("2026-10-21 09:00"))
    );
    app.patch(format!("/activities/{}/reschedule", timed.id))
        .acting_as(&crew.outsider)
        .form([("date", "2026-10-22")])
        .await
        .assert_not_found();
    Ok(())
}
