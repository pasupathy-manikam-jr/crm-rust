mod support;

use app::models::{Deal, Stage};
use laravel::testing::prelude::*;

async fn stages() -> laravel::Result<(Stage, Stage)> {
    Ok((
        support::stage("Proposal", 1, 50, "open").await?,
        support::stage("Won", 2, 100, "won").await?,
    ))
}

#[laravel::test]
async fn moving_a_deal_takes_the_stage_probability_and_closes_it_when_won(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let (proposal, won) = stages().await?;
    let deal = support::deal(&crew.rep, &proposal, "Racking").await?;
    assert_eq!(deal.probability, 50);
    let url = format!("/deals/{}/stage", deal.id);

    app.patch(&url)
        .acting_as(&crew.rep)
        .form([("stage_id", won.id.to_string().as_str())])
        .await
        .assert_redirect();
    let moved = Deal::find_or_fail(deal.id).await?;
    assert_eq!(moved.probability, 100);
    assert!(moved.closed_at.is_some());

    app.patch(&url)
        .acting_as(&crew.rep)
        .form([("stage_id", proposal.id.to_string().as_str())])
        .await
        .assert_redirect();
    assert!(Deal::find_or_fail(deal.id).await?.closed_at.is_none());
    Ok(())
}

#[laravel::test]
async fn another_teams_deal_cannot_be_moved(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let (proposal, won) = stages().await?;
    let deal = support::deal(&crew.outsider, &proposal, "Theirs").await?;

    app.patch(format!("/deals/{}/stage", deal.id))
        .acting_as(&crew.rep)
        .form([("stage_id", won.id.to_string().as_str())])
        .await
        .assert_not_found();
    assert_eq!(Deal::find_or_fail(deal.id).await?.stage_id, proposal.id);
    Ok(())
}

#[laravel::test]
async fn a_deal_needs_a_name_amount_and_stage_and_only_visible_accounts(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let hidden = support::account(&crew.outsider, "Hidden").await?;
    let (proposal, _) = stages().await?;
    let owner = crew.rep.id.to_string();

    app.post("/deals")
        .acting_as(&crew.rep)
        .form([("owner_id", owner.as_str())])
        .await
        .assert_invalid_messages(&[
            ("name", "The name field is required."),
            ("amount", "The amount field is required."),
            ("stage_id", "The stage id field is required."),
        ]);

    // Rules that depend on who's asking run once the form's own fields decode (a difference from PHP, which
    // reported every error at once; the pickers only offer visible records anyway).
    app.post("/deals")
        .acting_as(&crew.rep)
        .form([
            ("name", "Racking"),
            ("amount", "10"),
            ("stage_id", proposal.id.to_string().as_str()),
            ("account_id", hidden.id.to_string().as_str()),
            ("owner_id", owner.as_str()),
        ])
        .await
        .assert_invalid_messages(&[("account_id", "Choose one of your accounts.")]);
    Ok(())
}

#[laravel::test]
async fn adding_a_deal_takes_its_stage_probability(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let (proposal, _) = stages().await?;

    app.post("/deals")
        .acting_as(&crew.rep)
        .form([
            ("name", "Fleet tracking"),
            ("amount", "48250.50"),
            ("stage_id", proposal.id.to_string().as_str()),
            ("account_id", "none"),
            ("owner_id", crew.rep.id.to_string().as_str()),
        ])
        .await
        .assert_redirect();

    let deal = Deal::query()
        .filter(Deal::name.eq("Fleet tracking"))
        .first_or_fail()
        .await?;
    assert_eq!(deal.probability, 50);
    assert_eq!(deal.amount.to_string(), "48250.50");
    assert_eq!(deal.account_id, None);
    Ok(())
}

#[laravel::test]
async fn the_board_and_list_show_the_users_deals(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let (proposal, _) = stages().await?;
    support::deal(&crew.rep, &proposal, "Racking").await?;
    support::deal(&crew.outsider, &proposal, "Theirs").await?;

    app.get("/deals")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("deals/index")
        .equals("view", "board")
        .has_count("deals", 1)
        .equals("deals.0.name", "Racking")
        .has_count("stages", 2);

    app.get("/deals?view=list")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .equals("view", "list")
        .has_count("deals.data", 1)
        .equals("filters.view", "list");
    Ok(())
}

#[laravel::test]
async fn the_deal_page_shows_its_stage_and_options(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let (proposal, _) = stages().await?;
    let deal = support::deal(&crew.rep, &proposal, "Racking").await?;

    app.get(format!("/deals/{}", deal.id))
        .acting_as(&crew.admin)
        .await
        .assert_inertia()
        .component("deals/show")
        .equals("deal.stage.name", "Proposal")
        .has_count("stages", 2)
        .has("contacts")
        .has("history");
    Ok(())
}
