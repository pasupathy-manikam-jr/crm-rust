mod support;

use app::models::{Account, Contact, Deal, Lead};
use laravel::testing::prelude::*;

#[laravel::test]
async fn lists_search_filter_and_ignore_unknown_sort_columns(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::lead(&crew.rep, "Tan", "qualified").await?;
    support::lead(&crew.rep, "Lim", "new").await?;

    app.get("/leads?status=qualified&sort=password")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .component("leads/index")
        .has_count("leads.data", 1)
        .equals("leads.data.0.last_name", "Tan")
        .equals("filters.sort", "created_at")
        .equals("filters.direction", "desc")
        .equals("filters.status", "qualified");

    app.get("/leads?search=Lim")
        .acting_as(&crew.rep)
        .await
        .assert_inertia()
        .has_count("leads.data", 1)
        .equals("leads.data.0.last_name", "Lim");
    Ok(())
}

#[laravel::test]
async fn a_lead_needs_names_a_status_and_an_owner(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;

    app.post("/leads")
        .acting_as(&crew.rep)
        .await
        .assert_invalid(&["first_name", "last_name", "status", "owner_id"]);
    Ok(())
}

#[laravel::test]
async fn another_teams_lead_is_not_found(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let lead = support::lead(&crew.outsider, "Tan", "new").await?;

    app.get(format!("/leads/{}", lead.id))
        .acting_as(&crew.rep)
        .await
        .assert_not_found();
    app.put(format!("/leads/{}", lead.id))
        .acting_as(&crew.rep)
        .form([("first_name", "X")])
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn only_conversion_can_mark_a_lead_converted(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let lead = support::lead(&crew.rep, "Tan", "new").await?;
    let owner = crew.rep.id.to_string();

    app.put(format!("/leads/{}", lead.id))
        .acting_as(&crew.rep)
        .form([
            ("first_name", "A"),
            ("last_name", "B"),
            ("status", "converted"),
            ("owner_id", &owner),
        ])
        .await
        .assert_invalid(&["status"]);
    Ok(())
}

#[laravel::test]
async fn converting_a_lead_creates_account_contact_and_deal_owned_by_the_lead_owner(
    app: Application,
) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let proposal = support::stage("Proposal", 1, 50, "open").await?;
    let lead = support::lead(&crew.rep, "Zakaria", "qualified").await?;

    let response = app
        .post(format!("/leads/{}/convert", lead.id))
        .acting_as(&crew.admin)
        .form([
            ("account_mode", "new"),
            ("account_name", "Teraju Logistics"),
            ("create_deal", "on"),
            ("deal_name", "Fleet tracking"),
            ("deal_amount", "48250.50"),
            ("stage_id", proposal.id.to_string().as_str()),
        ])
        .await;

    let deal = Deal::query()
        .filter(Deal::name.eq("Fleet tracking"))
        .first_or_fail()
        .await?;
    response.assert_redirect_to(format!("/deals/{}", deal.id));
    let lead = Lead::find_or_fail(lead.id).await?;
    let account = Account::query()
        .filter(Account::name.eq("Teraju Logistics"))
        .first_or_fail()
        .await?;
    let contact = Contact::query()
        .filter(Contact::last_name.eq("Zakaria"))
        .first_or_fail()
        .await?;

    assert_eq!(lead.status, "converted");
    assert!(lead.converted_at.is_some());
    assert_eq!(
        (
            lead.converted_account_id,
            lead.converted_contact_id,
            lead.converted_deal_id
        ),
        (Some(account.id), Some(contact.id), Some(deal.id)),
    );
    assert_eq!(contact.account_id, Some(account.id));
    assert_eq!([account.owner_id, contact.owner_id, deal.owner_id], [crew.rep.id; 3]);
    assert_eq!(deal.amount.to_string(), "48250.50");
    assert_eq!(deal.probability, 50);
    Ok(())
}

#[laravel::test]
async fn converting_into_an_existing_account_without_a_deal(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    let lead = support::lead(&crew.rep, "Tan", "new").await?;

    app.post(format!("/leads/{}/convert", lead.id))
        .acting_as(&crew.rep)
        .form([
            ("account_mode", "existing"),
            ("account_id", account.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(format!("/accounts/{}", account.id));

    app.assert_database_count("accounts", 1).await;
    app.assert_database_count("deals", 0).await;
    assert_eq!(
        Lead::find_or_fail(lead.id).await?.converted_account_id,
        Some(account.id)
    );
    Ok(())
}

#[laravel::test]
async fn a_lead_cannot_be_converted_twice(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let lead = support::lead(&crew.rep, "Tan", "new").await?;
    let url = format!("/leads/{}/convert", lead.id);
    let input = [("account_mode", "new"), ("account_name", "Once Only Sdn Bhd")];

    app.post(&url).acting_as(&crew.rep).form(input).await.assert_redirect();
    app.post(&url)
        .acting_as(&crew.rep)
        .from(&format!("/leads/{}", lead.id))
        .form(input)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("toast.type", "error");

    app.assert_database_count("contacts", 1).await;
    app.assert_database_count("accounts", 1).await;
    Ok(())
}

#[laravel::test]
async fn conversion_validates_the_chosen_options_and_hides_other_teams_leads(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let lead = support::lead(&crew.rep, "Tan", "new").await?;

    app.post(format!("/leads/{}/convert", lead.id))
        .acting_as(&crew.rep)
        .form([("account_mode", "new"), ("create_deal", "on")])
        .await
        .assert_invalid_messages(&[
            ("account_name", "The account name field is required."),
            ("deal_name", "The deal name field is required."),
            ("deal_amount", "The amount field is required."),
        ]);
    assert!(Lead::find_or_fail(lead.id).await?.converted_at.is_none());

    let hidden = support::lead(&crew.outsider, "Lim", "new").await?;
    app.post(format!("/leads/{}/convert", hidden.id))
        .acting_as(&crew.rep)
        .form([("account_mode", "new"), ("account_name", "X")])
        .await
        .assert_not_found();
    Ok(())
}
