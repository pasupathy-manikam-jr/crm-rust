use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::i18n::t;
use crate::models::Team;

/// The CRM roles (PHP `App\Enums\UserRole`); each user holds one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Admin,
    SalesManager,
    SalesRep,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Admin, Role::SalesManager, Role::SalesRep];

    pub fn value(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::SalesManager => "sales-manager",
            Role::SalesRep => "sales-rep",
        }
    }

    pub fn parse(value: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|role| role.value() == value)
    }

    pub fn label(self) -> String {
        t(match self {
            Role::Admin => "Admin",
            Role::SalesManager => "Sales manager",
            Role::SalesRep => "Sales rep",
        })
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub locale: Option<String>,
    pub team_id: Option<u64>,
    pub role: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub two_factor_secret: Option<String>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<String>,
    #[serde(skip)]
    pub two_factor_confirmed_at: Option<Timestamp>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub team: BelongsTo<Option<Team>>,
}

impl User {
    pub fn crm_role(&self) -> Option<Role> {
        self.role.as_deref().and_then(Role::parse)
    }

    pub fn is_admin(&self) -> bool {
        self.crm_role() == Some(Role::Admin)
    }

    /// Gate `manage-users`: users, teams, workflows, holidays, mailboxes, webhooks, custom fields.
    pub fn can_manage_users(&self) -> bool {
        self.is_admin()
    }

    /// Gate `manage-catalog`: products, web forms and the inbox.
    pub fn can_manage_catalog(&self) -> bool {
        matches!(self.crm_role(), Some(Role::Admin | Role::SalesManager))
    }

    pub fn two_factor_enabled(&self) -> bool {
        self.two_factor_secret.is_some() && self.two_factor_confirmed_at.is_some()
    }

    /// Ids of the users whose records this user may see, or `None` for everyone's. A manager without a team, or a
    /// user without a role, sees only their own.
    pub async fn visible_owner_ids(&self) -> laravel::Result<Option<Vec<u64>>> {
        Ok(match (self.crm_role(), self.team_id) {
            (Some(Role::Admin), _) => None,
            (Some(Role::SalesManager), Some(team)) => {
                Some(User::query().filter(User::team_id.eq(team)).pluck(User::id).await?)
            }
            _ => Some(vec![self.id]),
        })
    }

    /// Whether a record owned by `owner_id` is within this user's visibility.
    pub async fn can_see_owner(&self, owner_id: u64) -> laravel::Result<bool> {
        Ok(self
            .visible_owner_ids()
            .await?
            .is_none_or(|ids| ids.contains(&owner_id)))
    }

    /// The users this user may give a record to: the same set whose records they can see.
    pub async fn assignable_owners(&self) -> laravel::Result<Vec<User>> {
        let ids = self.visible_owner_ids().await?;
        User::query()
            .when_some(ids, |query, ids| query.filter(User::id.is_in(ids)))
            .order_by(User::name)
            .get()
            .await
    }
}

/// Password reset links go to the user.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            role: "sales-rep",
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role("admin"))
    }

    pub fn manager(self) -> Self {
        self.state(|user, _| user.role("sales-manager"))
    }
}
