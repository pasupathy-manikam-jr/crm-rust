mod app;
pub mod clock;
pub mod config;
mod console;
pub mod crm;
pub mod events;
pub mod http;
pub mod i18n;
pub mod listeners;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
