use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
