use super::{
    service::{ConfigService, ConnectionStatus},
    preferences::{UserPreferences, UiPreferences, ReportPreferences},
    AppConfig, DatabaseConfig, ApiConfig, CacheConfig,
};
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::{info, warn};

/// Configuration API handlers
pub struct ConfigHandlers;

impl ConfigHandlers {
    /// Get current configuration (without sensitive data)
    pub async fn get_config(State(config_service): State<ConfigService>) -> Json<Value> {
        let config_manager = config_service.config_manager().await;
        let config = config_manager.get_config();
        
        Json(json!({
            "status": "success",
            "data": {
                "database": {
                    "enabled": config.database.enabled,
                    "configured": config.database.url.is_some(),
                    "max_connections": config.database.max_connections,
                    "connection_timeout": config.database.connection_timeout
                },
                "api": {
                    "enabled": config.api.enabled,
                    "configured": config.api.base_url.is_some() && config.api.token.is_some(),
                    "base_url": config.api.base_url,
                    "timeout": config.api.timeout,
                    "max_retries": config.api.max_retries
                },
                "cache": {
                    "enabled": config.cache.enabled,
                    "default_ttl": config.cache.default_ttl,
                    "max_connections": config.cache.max_connections
                },
                "server": {
                    "host": config.server.host,
                    "port": config.server.port,
                    "request_timeout": config.server.request_timeout,
                    "max_body_size": config.server.max_body_size
                },
                "security": {
                    "session_timeout": config.security.session_timeout,
                    "https_only": config.security.https_only,
                    "cors_origins": config.security.cors_origins
                }
            }
        }))
    }
    
    /// Update configuration
    pub async fn update_config(
        State(config_service): State<ConfigService>,
        Json(payload): Json<ConfigUpdatePayload>,
    ) -> Result<Json<Value>, StatusCode> {
        let mut config_manager = config_service.config_manager_mut().await;
        let mut config = config_manager.get_config().clone();
        
        // Update configuration based on payload
        if let Some(database) = payload.database {
            config.database = DatabaseConfig {
                url: database.url.or(config.database.url),
                enabled: database.enabled.unwrap_or(config.database.enabled),
                max_connections: database.max_connections.unwrap_or(config.database.max_connections),
                connection_timeout: database.connection_timeout.unwrap_or(config.database.connection_timeout),
            };
        }
        
        if let Some(api) = payload.api {
            config.api = ApiConfig {
                base_url: api.base_url.or(config.api.base_url),
                token: api.token.or(config.api.token),
                enabled: api.enabled.unwrap_or(config.api.enabled),
                timeout: api.timeout.unwrap_or(config.api.timeout),
                max_retries: api.max_retries.unwrap_or(config.api.max_retries),
            };
        }
        
        if let Some(cache) = payload.cache {
            config.cache = CacheConfig {
                url: cache.url.unwrap_or(config.cache.url),
                enabled: cache.enabled.unwrap_or(config.cache.enabled),
                default_ttl: cache.default_ttl.unwrap_or(config.cache.default_ttl),
                max_connections: cache.max_connections.unwrap_or(config.cache.max_connections),
            };
        }
        
        // Validate and save the updated configuration
        match config_manager.update_config(config).await {
            Ok(()) => {
                info!("Configuration updated successfully");
                Ok(Json(json!({
                    "status": "success",
                    "message": "Configuration updated successfully"
                })))
            },
            Err(e) => {
                warn!("Failed to update configuration: {}", e);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    }
    
    /// Test connection with provided configuration
    pub async fn test_connection(
        State(config_service): State<ConfigService>,
        Json(payload): Json<ConnectionTestPayload>,
    ) -> Json<Value> {
        let connection_tests = config_service.test_connections().await;
        
        let result = match payload.connection_type.as_str() {
            "database" => connection_tests.database,
            "api" => connection_tests.api,
            "cache" => connection_tests.cache,
            _ => ConnectionStatus::Error("Invalid connection type".to_string()),
        };
        
        Json(json!({
            "status": "success",
            "connection_type": payload.connection_type,
            "test_result": {
                "success": result.is_connected(),
                "status": result.to_string(),
                "timestamp": chrono::Utc::now().to_rfc3339()
            }
        }))
    }
    
    /// Get user preferences
    pub async fn get_user_preferences(State(config_service): State<ConfigService>) -> Json<Value> {
        let preferences_manager = config_service.preferences_manager().await;
        let preferences = preferences_manager.get_preferences();
        
        Json(json!({
            "status": "success",
            "data": preferences
        }))
    }
    
    /// Update user preferences
    pub async fn update_user_preferences(
        State(config_service): State<ConfigService>,
        Json(payload): Json<UserPreferences>,
    ) -> Result<Json<Value>, StatusCode> {
        let mut preferences_manager = config_service.preferences_manager_mut().await;
        
        match preferences_manager.update_preferences(payload).await {
            Ok(()) => {
                info!("User preferences updated successfully");
                Ok(Json(json!({
                    "status": "success",
                    "message": "User preferences updated successfully"
                })))
            },
            Err(e) => {
                warn!("Failed to update user preferences: {}", e);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    }
    
    /// Get selected accounts
    pub async fn get_selected_accounts(State(config_service): State<ConfigService>) -> Json<Value> {
        let preferences_manager = config_service.preferences_manager().await;
        let selected_accounts = preferences_manager.get_selected_accounts();
        
        Json(json!({
            "status": "success",
            "data": {
                "selected_account_ids": selected_accounts,
                "count": selected_accounts.len()
            }
        }))
    }
    
    /// Update selected accounts
    pub async fn update_selected_accounts(
        State(config_service): State<ConfigService>,
        Json(payload): Json<AccountSelectionPayload>,
    ) -> Result<Json<Value>, StatusCode> {
        let mut preferences_manager = config_service.preferences_manager_mut().await;
        
        match preferences_manager.update_selected_accounts(payload.account_ids).await {
            Ok(()) => {
                info!("Selected accounts updated successfully");
                Ok(Json(json!({
                    "status": "success",
                    "message": "Selected accounts updated successfully"
                })))
            },
            Err(e) => {
                warn!("Failed to update selected accounts: {}", e);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    }
    
    /// Export configuration and preferences
    pub async fn export_config(State(config_service): State<ConfigService>) -> Json<Value> {
        let preferences_manager = config_service.preferences_manager().await;
        
        match preferences_manager.export_preferences() {
            Ok(exported_data) => Json(json!({
                "status": "success",
                "data": exported_data,
                "export_timestamp": chrono::Utc::now().to_rfc3339()
            })),
            Err(e) => {
                warn!("Failed to export configuration: {}", e);
                Json(json!({
                    "status": "error",
                    "message": "Failed to export configuration"
                }))
            }
        }
    }
    
    /// Import configuration and preferences
    pub async fn import_config(
        State(config_service): State<ConfigService>,
        Json(payload): Json<ConfigImportPayload>,
    ) -> Result<Json<Value>, StatusCode> {
        let mut preferences_manager = config_service.preferences_manager_mut().await;
        
        match preferences_manager.import_preferences(&payload.data).await {
            Ok(()) => {
                info!("Configuration imported successfully");
                Ok(Json(json!({
                    "status": "success",
                    "message": "Configuration imported successfully"
                })))
            },
            Err(e) => {
                warn!("Failed to import configuration: {}", e);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    }
}

/// Payload structures for API endpoints

#[derive(Debug, Deserialize)]
pub struct ConfigUpdatePayload {
    pub database: Option<DatabaseUpdatePayload>,
    pub api: Option<ApiUpdatePayload>,
    pub cache: Option<CacheUpdatePayload>,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseUpdatePayload {
    pub url: Option<String>,
    pub enabled: Option<bool>,
    pub max_connections: Option<u32>,
    pub connection_timeout: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct ApiUpdatePayload {
    pub base_url: Option<String>,
    pub token: Option<String>,
    pub enabled: Option<bool>,
    pub timeout: Option<u64>,
    pub max_retries: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct CacheUpdatePayload {
    pub url: Option<String>,
    pub enabled: Option<bool>,
    pub default_ttl: Option<u64>,
    pub max_connections: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ConnectionTestPayload {
    pub connection_type: String,
}

#[derive(Debug, Deserialize)]
pub struct AccountSelectionPayload {
    pub account_ids: Vec<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ConfigImportPayload {
    pub data: String,
}