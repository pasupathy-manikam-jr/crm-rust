mod support;

use app::models::{Deal, Lead};
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

#[laravel::test]
async fn deals_sum_by_stage_with_names_and_only_visible_records(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let proposal = support::stage("Proposal", 1, 50, "open").await?;
    let won = support::stage("Won", 2, 100, "won").await?;
    for (owner, stage, amount) in [
        (&crew.rep, &proposal, 1000),
        (&crew.rep, &proposal, 500),
        (&crew.rep, &won, 4000),
        (&crew.outsider, &won, 99999),
    ] {
        let mut deal: Deal = support::deal(owner, stage, "Deal").await?;
        update!(deal {
            amount: Decimal::from(amount)
        })
        .await?;
    }

    app.get("/reports?module=deals&group=stage&measure=amount")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("reports/index")
        .equals(
            "rows",
            json!([{ "label": "Won", "value": 4000.0 }, { "label": "Proposal", "value": 1500.0 }]),
        )
        .equals("total", 5500.0);
    Ok(())
}

#[laravel::test]
async fn leads_count_by_status_respect_the_date_range_and_unknown_options_fall_back(
    app: Application,
) -> laravel::Result<()> {
    let crew = support::crew().await?;
    for (status, created) in [
        ("new", "2026-09-10T04:00:00Z"),
        ("new", "2026-10-02T04:00:00Z"),
        ("lost", "2026-10-03T04:00:00Z"),
    ] {
        let mut lead: Lead = support::lead(&crew.rep, "Zakaria", status).await?;
        update!(lead {
            created_at: created.parse::<Timestamp>()?
        })
        .await?;
    }

    app.get("/reports?module=leads&group=status&from=2026-10-01&to=2026-10-31")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals("total", 2.0)
        .has_count("rows", 2);

    app.get("/reports?module=leads&group=month")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals(
            "rows",
            json!([{ "label": "2026-09", "value": 1.0 }, { "label": "2026-10", "value": 2.0 }]),
        );

    app.get("/reports?module=nope&group=1;drop&measure=x")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals("filters.module", "deals")
        .equals("filters.group", "stage")
        .equals("filters.measure", "amount");
    Ok(())
}

#[laravel::test]
async fn reports_export_as_csv(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::lead(&crew.rep, "Zakaria", "qualified").await?;

    let response = app
        .get("/reports?module=leads&group=status&format=csv")
        .acting_as(&crew.rep)
        .await;
    response.assert_ok().assert_download("report-leads-status.csv");
    assert_eq!(response.text(), "Status,\"Number of leads\"\nQualified,1\n");
    Ok(())
}
