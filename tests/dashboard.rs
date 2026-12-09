use app::models::{Deal, Stage, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn open_stage() -> laravel::Result<Stage> {
    create!(Stage {
        name: "Proposal",
        position: 1u16,
        probability: 50u8,
        kind: "open"
    })
    .await
}

#[laravel::test]
async fn the_dashboard_sums_the_open_pipeline(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let stage = open_stage().await?;
    for amount in [1000, 3000] {
        create!(Deal {
            name: "Fleet",
            stage_id: stage.id,
            amount: Decimal::from(amount),
            probability: 50u8,
            owner_id: admin.id
        })
        .await?;
    }

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("dashboard")
        .equals("stats.openAmount", 4000.0)
        .equals("stats.openCount", 2)
        .equals("stats.weightedAmount", 2000.0)
        .has_count("byStage", 1)
        .equals("byStage.0.count", 2);
    Ok(())
}

#[laravel::test]
async fn a_rep_sees_only_their_own_deals(app: Application) -> laravel::Result<()> {
    let rep = User::factory().create().await?;
    let other = User::factory().create().await?;
    let stage = open_stage().await?;
    create!(Deal {
        name: "Mine",
        stage_id: stage.id,
        amount: Decimal::from(500),
        probability: 50u8,
        owner_id: rep.id
    })
    .await?;
    create!(Deal {
        name: "Theirs",
        stage_id: stage.id,
        amount: Decimal::from(900),
        probability: 50u8,
        owner_id: other.id
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&rep)
        .await
        .assert_inertia()
        .equals("stats.openCount", 1)
        .equals("stats.openAmount", 500.0);
    Ok(())
}
