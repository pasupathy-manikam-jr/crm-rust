#![allow(dead_code)]

use app::models::{Account, Contact, Deal, Lead, Stage, Team, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;

/// A sales manager and rep on one team, a rep on another, and an admin (PHP `CrmRecordsTest::setUp`).
pub struct Crew {
    pub admin: User,
    pub manager: User,
    pub rep: User,
    pub outsider: User,
}

pub async fn crew() -> laravel::Result<Crew> {
    let team = create!(Team { name: "North" }).await?;
    let other = create!(Team { name: "South" }).await?;
    Ok(Crew {
        admin: User::factory().admin().create().await?,
        manager: on_team(User::factory().manager().create().await?, &team).await?,
        rep: on_team(User::factory().create().await?, &team).await?,
        outsider: on_team(User::factory().create().await?, &other).await?,
    })
}

async fn on_team(mut user: User, team: &Team) -> laravel::Result<User> {
    update!(user { team_id: team.id }).await?;
    Ok(user)
}

pub async fn account(owner: &User, name: &str) -> laravel::Result<Account> {
    create!(Account {
        name,
        owner_id: owner.id
    })
    .await
}

pub async fn contact(owner: &User, last_name: &str, account_id: Option<u64>) -> laravel::Result<Contact> {
    create!(Contact {
        first_name: "Aina",
        last_name,
        account_id,
        owner_id: owner.id
    })
    .await
}

pub async fn lead(owner: &User, last_name: &str, status: &str) -> laravel::Result<Lead> {
    create!(Lead {
        first_name: "Hafiz",
        last_name,
        company: "Teraju",
        status,
        owner_id: owner.id
    })
    .await
}

pub async fn stage(name: &str, position: u16, probability: u8, kind: &str) -> laravel::Result<Stage> {
    create!(Stage {
        name,
        position,
        probability,
        kind
    })
    .await
}

pub async fn deal(owner: &User, stage: &Stage, name: &str) -> laravel::Result<Deal> {
    create!(Deal {
        name,
        stage_id: stage.id,
        amount: Decimal::from(1000),
        owner_id: owner.id
    })
    .await
}
