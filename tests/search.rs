mod support;

use app::models::{Contract, SupportCase, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::Value;

async fn titles(app: &Application, q: &str, viewer: &User) -> Vec<String> {
    let q: String = form_urlencoded::byte_serialize(q.as_bytes()).collect();
    let response = app
        .get(format!("/search?q={q}"))
        .acting_as(viewer)
        .header("accept", "application/json")
        .await;
    response.assert_ok();
    let mut titles: Vec<String> = response.json()["results"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|result: &Value| {
            format!(
                "{}:{}",
                result["type"].as_str().unwrap_or_default(),
                result["title"].as_str().unwrap_or_default()
            )
        })
        .collect();
    titles.sort();
    titles
}

#[laravel::test]
async fn it_finds_every_record_type_by_name(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let rep = &crew.rep;
    let mut lead = support::lead(rep, "Teraju", "new").await?;
    laravel::model::update!(lead {
        first_name: "Aina",
        company: None::<String>
    })
    .await?;
    support::contact(rep, "Teraju", None).await?;
    let account = support::account(rep, "Teraju Logistics").await?;
    let stage = support::stage("Proposal", 1, 50, "open").await?;
    support::deal(rep, &stage, "Teraju fleet").await?;
    create!(SupportCase {
        number: "CS-0001",
        subject: "Teraju tracker offline",
        sla_due_at: laravel::now(),
        owner_id: rep.id,
    })
    .await?;
    create!(Contract {
        name: "Teraju support",
        account_id: account.id,
        start_date: date(2026, 1, 1),
        end_date: date(2026, 12, 31),
        owner_id: rep.id,
    })
    .await?;

    assert_eq!(
        titles(&app, "teraju", rep).await,
        [
            "account:Teraju Logistics",
            "case:CS-0001 Teraju tracker offline",
            "contact:Aina Teraju",
            "contract:Teraju support",
            "deal:Teraju fleet",
            "lead:Aina Teraju",
        ]
    );
    Ok(())
}

#[laravel::test]
async fn full_names_company_email_and_phone_digits_match(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut lead = support::lead(&crew.rep, "Williamson", "new").await?;
    laravel::model::update!(lead {
        first_name: "Wilhelm",
        company: "Hyatt Group",
        email: "w@hyatt.example",
        phone: "+1-463-881-4792",
    })
    .await?;

    for q in ["Wilhelm Williamson", "hyatt group", "w@hyatt", "4638814792", "881 4792"] {
        assert_eq!(
            titles(&app, q, &crew.rep).await,
            ["lead:Wilhelm Williamson"],
            "query: {q}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn results_only_include_records_the_user_can_see(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::account(&crew.outsider, "Hidden Sdn Bhd").await?;

    assert!(titles(&app, "Hidden", &crew.rep).await.is_empty());
    assert_eq!(titles(&app, "Hidden", &crew.outsider).await, ["account:Hidden Sdn Bhd"]);
    Ok(())
}

#[laravel::test]
async fn short_queries_return_nothing_and_wildcards_are_literal(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    support::account(&crew.rep, "Anything").await?;

    assert!(titles(&app, "A", &crew.rep).await.is_empty());
    assert!(titles(&app, "%%", &crew.rep).await.is_empty());
    Ok(())
}

#[laravel::test]
async fn guests_cannot_search(app: Application) {
    app.get("/search?q=abc")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn case_and_contract_results_link_to_their_pages(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let account = support::account(&crew.rep, "Acme").await?;
    let case = create!(SupportCase {
        subject: "Teraju tracker offline",
        owner_id: crew.rep.id,
    })
    .await?;
    let contract = create!(Contract {
        name: "Teraju support",
        account_id: account.id,
        start_date: date(2026, 1, 1),
        end_date: date(2026, 12, 31),
        owner_id: crew.rep.id,
    })
    .await?;

    let response = app
        .get("/search?q=teraju")
        .acting_as(&crew.rep)
        .header("accept", "application/json")
        .await;
    let urls: Vec<String> = response.json()["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|result: &Value| result["url"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(
        urls,
        [
            format!("http://localhost/cases/{}", case.id),
            format!("http://localhost/contracts/{}", contract.id),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn a_deleted_account_is_not_shown_as_a_subtitle(app: Application) -> laravel::Result<()> {
    let crew = support::crew().await?;
    let mut account = support::account(&crew.rep, "Gone Sdn Bhd").await?;
    support::contact(&crew.rep, "Rahman", Some(account.id)).await?;
    update!(account {
        deleted_at: Some(laravel::time::Timestamp::now())
    })
    .await?;

    let response = app
        .get("/search?q=Rahman")
        .acting_as(&crew.rep)
        .header("accept", "application/json")
        .await;
    response.assert_ok();
    assert_eq!(response.json()["results"][0]["subtitle"], Value::Null);
    Ok(())
}
