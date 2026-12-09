mod support;

use app::clock;
use app::models::{Activity, Deal, Lead, Quote, Team, User, WorkflowRule};
use app::notifications::QuoteApproval;
use laravel::mail::{self, Message};
use laravel::model::{create, update};
use laravel::notification;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn on_the_eighth(app: &Application) {
    app.travel_to(clock::parse_local("2026-10-08 10:00").expect("a valid local time"));
}

async fn rule(module: &str, event: &str, conditions: Value, actions: Value) -> laravel::Result<WorkflowRule> {
    create!(WorkflowRule {
        name: "Rule",
        module,
        event,
        conditions,
        actions,
        active: true,
    })
    .await
}

#[laravel::test]
async fn an_admin_saves_a_rule_and_invalid_actions_are_rejected(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/workflows")
        .from("/workflows")
        .acting_as(&crew.admin)
        .json(json!({
            "name": "Hot website leads",
            "module": "lead",
            "event": "created",
            "active": "1",
            "conditions": [{ "field": "source", "operator": "equals", "value": "website" }],
            "actions": [{ "type": "create_task", "subject": "Call {first_name}", "due_in_days": "1" }],
        }))
        .await
        .assert_redirect_back_without_errors();
    let saved = WorkflowRule::query().first_or_fail().await?;
    assert_eq!(
        saved.actions,
        json!([{ "type": "create_task", "subject": "Call {first_name}", "due_in_days": "1" }])
    );
    assert!(saved.active);

    app.post("/workflows")
        .acting_as(&crew.admin)
        .json(json!({
            "name": "Bad",
            "module": "quote",
            "event": "saved",
            "conditions": [{ "field": "total", "operator": "greater_than", "value": "" }],
            "actions": [{ "type": "create_task", "subject": "x" }, { "type": "set_field", "field": "total", "value": "1" }],
        }))
        .await
        .assert_invalid(&["conditions.0.value", "actions.0.type", "actions.1.field"]);

    app.get("/workflows").acting_as(&crew.rep).await.assert_forbidden();
    app.get("/workflows")
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("workflows/index")
        .has_count("rules", 1);

    app.put(format!("/workflows/{}", saved.id))
        .from("/workflows")
        .acting_as(&crew.admin)
        .json(json!({
            "name": "Website leads",
            "module": "lead",
            "event": "saved",
            "actions": [{ "type": "set_field", "field": "status", "value": "contacted", "subject": "dropped" }],
        }))
        .await
        .assert_redirect_back_without_errors();
    let saved = WorkflowRule::find_or_fail(saved.id).await?;
    assert_eq!(
        (saved.name.as_str(), saved.active, &saved.conditions, &saved.actions),
        (
            "Website leads",
            false,
            &json!([]),
            &json!([{ "type": "set_field", "field": "status", "value": "contacted" }])
        )
    );
    app.delete(format!("/workflows/{}", saved.id))
        .from("/workflows")
        .acting_as(&crew.admin)
        .await
        .assert_redirect_back();
    assert_eq!(WorkflowRule::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_matching_rule_sets_a_field_creates_a_task_and_emails(app: Application) -> laravel::Result<()> {
    on_the_eighth(&app);
    let mail = mail::fake();
    let crew = support::crew().await?;
    rule(
        "lead",
        "created",
        json!([{ "field": "source", "operator": "equals", "value": "website" }]),
        json!([
            { "type": "set_field", "field": "status", "value": "contacted" },
            { "type": "create_task", "subject": "Call {first_name} at {company}", "due_in_days": "2" },
            { "type": "send_email", "to": "owner", "subject": "New lead {first_name}", "body": "See {url}" },
        ]),
    )
    .await?;

    let lead = create!(Lead {
        first_name: "Aina",
        last_name: "Rahman",
        company: "Acme",
        source: "website",
        status: "new",
        owner_id: crew.rep.id,
    })
    .await?;
    create!(Lead {
        first_name: "Hafiz",
        last_name: "Ali",
        source: "referral",
        status: "new",
        owner_id: crew.rep.id,
    })
    .await?;

    assert_eq!(Lead::find_or_fail(lead.id).await?.status, "contacted");
    let tasks = Activity::query().get().await?;
    assert_eq!(tasks.len(), 1);
    let task = &tasks[0];
    assert_eq!(
        (task.subject.as_str(), task.owner_id, task.regarding_id),
        ("Call Aina at Acme", crew.rep.id, Some(lead.id))
    );
    assert_eq!(task.due_at, clock::parse_local("2026-10-10 09:00"));
    mail.assert_sent_where::<Message>(|sent| {
        sent.has_to(&crew.rep.email)
            && sent.subject() == "New lead Aina"
            && sent
                .text()
                .is_some_and(|text| text.contains(&format!("/leads/{}", lead.id)))
    });
    assert_eq!(WorkflowRule::query().first_or_fail().await?.runs_count, 1);
    Ok(())
}

#[laravel::test]
async fn changed_and_comparison_conditions_on_update(_app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    rule(
        "deal",
        "updated",
        json!([
            { "field": "amount", "operator": "changed" },
            { "field": "amount", "operator": "greater_than", "value": "50000" },
        ]),
        json!([{ "type": "create_task", "subject": "Big deal: {name}" }]),
    )
    .await?;
    let stage = support::stage("Qualify", 1, 10, "open").await?;
    let mut deal: Deal = support::deal(&crew.rep, &stage, "Fleet").await?;

    update!(deal { name: "Renamed" }).await?;
    update!(deal {
        amount: Decimal::from(9000)
    })
    .await?;
    assert_eq!(Activity::query().count().await?, 0);

    update!(deal {
        amount: Decimal::from(60000)
    })
    .await?;
    let tasks = Activity::query().get().await?;
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].subject, "Big deal: Renamed");
    Ok(())
}

#[laravel::test]
async fn a_discounted_quote_waits_for_a_team_manager_who_approves_or_rejects_it(
    app: Application,
) -> laravel::Result<()> {
    let notifications = notification::fake();
    let crew = support::crew().await?;
    let east = create!(Team { name: "East" }).await?;
    let mut other_manager = User::factory().manager().create().await?;
    update!(other_manager { team_id: east.id }).await?;
    rule(
        "quote",
        "saved",
        json!([{ "field": "discount_percent", "operator": "greater_than", "value": "15" }]),
        json!([{ "type": "require_approval" }]),
    )
    .await?;
    let line = |discount: &str| {
        json!({
            "owner_id": crew.rep.id.to_string(), "account_id": "none", "contact_id": "none", "deal_id": "none",
            "items": [{ "description": "Tracker", "quantity": "1", "unit_price": "1000", "discount_percent": discount, "tax_rate": "0" }],
        })
    };
    let latest = || Quote::query().order_by(Quote::id.desc()).first_or_fail();

    // 10% passes straight through; 20% is locked for approval.
    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(line("10"))
        .await
        .assert_redirect();
    assert_eq!(latest().await?.status, "draft");
    app.post("/quotes")
        .acting_as(&crew.rep)
        .json(line("20"))
        .await
        .assert_redirect();
    let quote = latest().await?;
    assert_eq!(quote.status, "pending_approval");
    notifications.assert_sent_to::<QuoteApproval>(&crew.manager);
    notifications.assert_sent_to::<QuoteApproval>(&crew.admin);
    notifications.assert_not_sent_to::<QuoteApproval>(&other_manager);
    notifications.assert_not_sent_to::<QuoteApproval>(&crew.rep);

    // Locked: the owner can't edit or send it, and can't approve their own.
    let url = format!("/quotes/{}", quote.id);
    let approval = format!("/quotes/{}/approval", quote.id);
    let status = format!("/quotes/{}/status", quote.id);
    app.put(&url)
        .acting_as(&crew.rep)
        .json(line("20"))
        .await
        .assert_forbidden();
    app.patch(&status)
        .acting_as(&crew.rep)
        .form([("status", "sent")])
        .await
        .assert_forbidden();
    app.post(&approval)
        .acting_as(&crew.rep)
        .form([("decision", "approved")])
        .await
        .assert_forbidden();

    app.post(&approval)
        .acting_as(&crew.manager)
        .form([("decision", "rejected"), ("note", "Max 15%")])
        .await
        .assert_redirect();
    let rejected = Quote::find_or_fail(quote.id).await?;
    assert_eq!(
        (rejected.status.as_str(), rejected.approval_decision.as_deref()),
        ("draft", Some("rejected"))
    );
    notifications.assert_sent_to::<QuoteApproval>(&crew.rep);

    // Editing clears the decision, so the rule looks again and locks it; this time it's approved and stays a draft.
    app.put(&url)
        .acting_as(&crew.rep)
        .json(line("18"))
        .await
        .assert_redirect();
    assert_eq!(Quote::find_or_fail(quote.id).await?.status, "pending_approval");
    app.post(&approval)
        .acting_as(&crew.manager)
        .form([("decision", "approved")])
        .await
        .assert_redirect();
    app.patch(&status)
        .acting_as(&crew.rep)
        .form([("status", "sent")])
        .await
        .assert_redirect();
    let sent = Quote::find_or_fail(quote.id).await?;
    assert_eq!(
        (sent.status.as_str(), sent.approval_decision.as_deref()),
        ("sent", Some("approved"))
    );
    Ok(())
}
