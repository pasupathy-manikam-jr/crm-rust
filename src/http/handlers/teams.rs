//! PHP `TeamController` (`can:manage-users`).

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Value, json};

use crate::crm;
use crate::i18n::tr;
use crate::models::Team;

#[laravel::input]
pub struct TeamForm {
    #[validate(required, max_length(255))]
    name: String,
}

impl ValidatesRequest for TeamForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let editing: Option<u64> = request.route("team").and_then(|id| id.parse().ok());
        Ok(rules.field("name", [Rule::unique(Team::name).ignore(editing)]))
    }
}

pub async fn index() -> laravel::Result<Page> {
    let teams: Vec<Value> = Team::query()
        .with_count(Team::users)
        .order_by(Team::name)
        .get()
        .await?
        .iter()
        .map(|team| json!({ "id": team.id, "name": team.name, "users_count": team.users.count() }))
        .collect();

    Ok(inertia::render("teams/index", props! { teams => teams }))
}

pub async fn store(Valid(input): Valid<TeamForm>) -> laravel::Result<Redirect> {
    let team = create!(Team { name: input.name }).await?;
    crm::toast("success", tr(":name added.", &[("name", &team.name)]))?;

    Ok(Redirect::back())
}

pub async fn update(mut team: Team, Valid(input): Valid<TeamForm>) -> laravel::Result<Redirect> {
    update!(team { name: input.name }).await?;
    crm::toast("success", tr(":name updated.", &[("name", &team.name)]))?;

    Ok(Redirect::back())
}

/// Its members stay, without a team (the foreign key nulls `users.team_id`).
pub async fn destroy(team: Team) -> laravel::Result<Redirect> {
    let name = team.name.clone();
    team.delete().await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}
