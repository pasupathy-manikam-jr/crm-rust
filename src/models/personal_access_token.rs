use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

/// Sanctum's `personal_access_tokens` row: `token` is the SHA-256 hex of the secret after `{id}|`, `abilities` a
/// JSON list (`["read"]` or `["read","write"]`).
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub tokenable_type: String,
    pub tokenable_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub abilities: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl PersonalAccessToken {
    /// The morph type Sanctum writes for the PHP `App\Models\User`.
    pub const USER_TYPE: &str = "App\\Models\\User";

    pub fn ability_list(&self) -> Vec<String> {
        self.abilities
            .as_deref()
            .and_then(|json| serde_json::from_str(json).ok())
            .unwrap_or_default()
    }

    pub fn owned_by(user: &User) -> laravel::db::Condition {
        PersonalAccessToken::tokenable_type.eq(Self::USER_TYPE) & PersonalAccessToken::tokenable_id.eq(user.id)
    }
}
