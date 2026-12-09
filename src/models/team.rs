use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub users: HasMany<User>,
}
