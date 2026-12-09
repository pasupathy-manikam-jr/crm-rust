//! PHP `UserController` and `UserRequest` (`can:manage-users`): the CRM's logins, their role and team.

use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::json;

use crate::crm::{self, list::ListQuery, rules};
use crate::i18n::{t, tr};
use crate::models::{Account, Activity, Contact, Deal, Lead, Quote, Role, Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, one_of("admin", "sales-manager", "sales-rep"))]
    role: String,
    #[validate(exists(Team::id))]
    team_id: Option<u64>,
    #[validate(required, password)]
    password: Password,
}

/// As `NewUser`; a blank password keeps the current one.
#[laravel::input]
pub struct UserForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(required, one_of("admin", "sales-manager", "sales-rep"))]
    role: String,
    #[validate(exists(Team::id))]
    team_id: Option<u64>,
    #[validate(password)]
    password: Option<Password>,
}

impl ValidatesRequest for UserForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    /// An admin can't take away their own admin access and lock themselves out.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let me = rules::user(request).await?;
        if request.route("user") != Some(me.id.to_string().as_str()) {
            return Ok(rules);
        }
        Ok(rules.field(
            "role",
            [Rule::one_of([Role::Admin.value()]).message(t("You can't remove your own admin role."))],
        ))
    }
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let query = ListQuery::from_request(&request);
    let search = query.get("search");
    let users = User::query()
        .with(User::team)
        .when(!search.is_empty(), |builder| {
            builder.filter(User::name.contains(search) | User::email.contains(search))
        })
        .order_by(User::name)
        .paginate(25)
        .await?
        .with_query_string()
        .map(|user| {
            let role = user.crm_role();
            json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "role": role.map(Role::value),
                "role_label": role.map(Role::label),
                "team_id": user.team_id,
                "team": user.team.try_loaded().and_then(Option::as_ref).map(|team| team.name.clone()),
            })
        });
    let roles: Vec<_> = Role::ALL
        .iter()
        .map(|role| json!({ "value": role.value(), "label": role.label() }))
        .collect();
    let teams: Vec<_> = Team::query()
        .order_by(Team::name)
        .get()
        .await?
        .iter()
        .map(|team| json!({ "id": team.id, "name": team.name }))
        .collect();

    Ok(inertia::render(
        "users/index",
        props! {
            users => users,
            filters => json!({ "search": search }),
            roles => roles,
            teams => teams,
        },
    ))
}

pub async fn store(Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &input.name,
        email: &input.email,
        team_id: input.team_id,
        role: &input.role,
        password: &input.password,
        email_verified_at: laravel::now(),
    })
    .await?;
    crm::toast("success", tr(":name added.", &[("name", &user.name)]))?;

    Ok(redirect!(index))
}

pub async fn update(mut user: User, Valid(input): Valid<UserForm>) -> laravel::Result<Redirect> {
    update!(user {
        name: &input.name,
        email: &input.email,
        team_id: input.team_id,
        role: &input.role,
    })
    .await?;
    if let Some(password) = &input.password {
        update!(user { password: password }).await?;
    }
    crm::toast("success", tr(":name updated.", &[("name", &user.name)]))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(me): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if user.id == me.id {
        crm::toast("error", t("You can't delete your own account here."))?;
        return Ok(Redirect::back());
    }
    if owns_records(&user).await? {
        crm::toast(
            "error",
            tr(
                ":name still owns accounts, contacts or leads. Give them to someone else first.",
                &[("name", &user.name)],
            ),
        )?;
        return Ok(Redirect::back());
    }

    let name = user.name.clone();
    user.delete().await?;
    crm::toast("success", tr(":name deleted.", &[("name", &name)]))?;

    Ok(Redirect::back())
}

/// PHP `User::ownsRecords`: owned accounts, contacts, leads, deals, activities or quotes, deleted ones included.
async fn owns_records(user: &User) -> laravel::Result<bool> {
    Ok(Account::query().filter(Account::owner_id.eq(user.id)).exists().await?
        || Contact::query().filter(Contact::owner_id.eq(user.id)).exists().await?
        || Lead::query().filter(Lead::owner_id.eq(user.id)).exists().await?
        || Deal::query().filter(Deal::owner_id.eq(user.id)).exists().await?
        || Activity::query()
            .filter(Activity::owner_id.eq(user.id))
            .exists()
            .await?
        || Quote::query().filter(Quote::owner_id.eq(user.id)).exists().await?)
}
