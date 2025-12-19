pub mod health;
pub mod database;
pub mod api;
pub mod data_source;
pub mod cache;
pub mod reporting;
pub mod api_server;
pub mod simple_server;
pub mod config;

#[cfg(test)]
mod integration_test;
#[cfg(test)]
mod verification;

pub use health::*;
pub use database::*;
pub use api::*;
pub use data_source::*;
pub use cache::*;
pub use reporting::*;
pub use api_server::*;
pub use simple_server::*;
pub use config::{
    ConfigManager, 
    preferences::{PreferencesManager, UserPreferences},
    service::{ConfigService, ServiceStatus, ConnectionTestResults, ConnectionStatus},
    api_handlers::ConfigHandlers,
};