use super::{ConfigManager, preferences::PreferencesManager};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

/// Configuration service that manages both app config and user preferences
#[derive(Clone)]
pub struct ConfigService {
    config_manager: Arc<RwLock<ConfigManager>>,
    preferences_manager: Arc<RwLock<PreferencesManager>>,
}

impl ConfigService {
    /// Create a new configuration service
    pub async fn new() -> Result<Self> {
        let config_manager = ConfigManager::new().await?;
        let preferences_manager = PreferencesManager::new().await?;
        
        info!("Configuration service initialized");
        
        Ok(Self {
            config_manager: Arc::new(RwLock::new(config_manager)),
            preferences_manager: Arc::new(RwLock::new(preferences_manager)),
        })
    }
    
    /// Get the configuration manager
    pub async fn config_manager(&self) -> tokio::sync::RwLockReadGuard<'_, ConfigManager> {
        self.config_manager.read().await
    }
    
    /// Get the preferences manager
    pub async fn preferences_manager(&self) -> tokio::sync::RwLockReadGuard<'_, PreferencesManager> {
        self.preferences_manager.read().await
    }
    
    /// Get a mutable reference to the configuration manager
    pub async fn config_manager_mut(&self) -> tokio::sync::RwLockWriteGuard<'_, ConfigManager> {
        self.config_manager.write().await
    }
    
    /// Get a mutable reference to the preferences manager
    pub async fn preferences_manager_mut(&self) -> tokio::sync::RwLockWriteGuard<'_, PreferencesManager> {
        self.preferences_manager.write().await
    }
    
    /// Check if the service is properly configured
    pub async fn is_configured(&self) -> bool {
        let config = self.config_manager().await;
        let app_config = config.get_config();
        
        // Service is configured if at least one data source is enabled and configured
        (app_config.database.enabled && app_config.database.url.is_some()) ||
        (app_config.api.enabled && app_config.api.base_url.is_some() && app_config.api.token.is_some())
    }
    
    /// Test all configured connections
    pub async fn test_connections(&self) -> ConnectionTestResults {
        let config = self.config_manager().await;
        
        let database_result = if config.get_config().database.enabled {
            match config.test_database_connection().await {
                Ok(success) => if success { 
                    ConnectionStatus::Connected 
                } else { 
                    ConnectionStatus::NotConfigured 
                },
                Err(e) => {
                    warn!("Database connection test failed: {}", e);
                    ConnectionStatus::Error(e.to_string())
                }
            }
        } else {
            ConnectionStatus::Disabled
        };
        
        let api_result = if config.get_config().api.enabled {
            match config.test_api_connection().await {
                Ok(success) => if success { 
                    ConnectionStatus::Connected 
                } else { 
                    ConnectionStatus::NotConfigured 
                },
                Err(e) => {
                    warn!("API connection test failed: {}", e);
                    ConnectionStatus::Error(e.to_string())
                }
            }
        } else {
            ConnectionStatus::Disabled
        };
        
        let cache_result = if config.get_config().cache.enabled {
            // For now, assume cache is working if enabled
            // This would be replaced with actual Redis connection testing
            ConnectionStatus::Connected
        } else {
            ConnectionStatus::Disabled
        };
        
        ConnectionTestResults {
            database: database_result,
            api: api_result,
            cache: cache_result,
        }
    }
    
    /// Get service status for health checks
    pub async fn get_service_status(&self) -> ServiceStatus {
        let is_configured = self.is_configured().await;
        let connection_tests = self.test_connections().await;
        
        let ready_for_reports = is_configured && (
            connection_tests.database.is_connected() || 
            connection_tests.api.is_connected()
        );
        
        ServiceStatus {
            configured: is_configured,
            connections: connection_tests,
            ready_for_reports,
        }
    }
}

/// Connection test results
#[derive(Debug, Clone)]
pub struct ConnectionTestResults {
    pub database: ConnectionStatus,
    pub api: ConnectionStatus,
    pub cache: ConnectionStatus,
}

/// Connection status for individual services
#[derive(Debug, Clone)]
pub enum ConnectionStatus {
    Connected,
    Disabled,
    NotConfigured,
    Error(String),
}

impl ConnectionStatus {
    pub fn is_connected(&self) -> bool {
        matches!(self, ConnectionStatus::Connected)
    }
    
    pub fn to_string(&self) -> String {
        match self {
            ConnectionStatus::Connected => "connected".to_string(),
            ConnectionStatus::Disabled => "disabled".to_string(),
            ConnectionStatus::NotConfigured => "not_configured".to_string(),
            ConnectionStatus::Error(e) => format!("error: {}", e),
        }
    }
}

/// Overall service status
#[derive(Debug, Clone)]
pub struct ServiceStatus {
    pub configured: bool,
    pub connections: ConnectionTestResults,
    pub ready_for_reports: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_config_service_creation() {
        let service = ConfigService::new().await.unwrap();
        
        // Should be able to access both managers
        let _config = service.config_manager().await;
        let _prefs = service.preferences_manager().await;
    }
    
    #[tokio::test]
    async fn test_service_status() {
        let service = ConfigService::new().await.unwrap();
        let status = service.get_service_status().await;
        
        // With default configuration, service should not be configured
        assert!(!status.configured);
        assert!(!status.ready_for_reports);
    }
    
    #[tokio::test]
    async fn test_connection_status() {
        let service = ConfigService::new().await.unwrap();
        let results = service.test_connections().await;
        
        // With default configuration, all should be disabled
        assert!(matches!(results.database, ConnectionStatus::Disabled));
        assert!(matches!(results.api, ConnectionStatus::Disabled));
        assert!(matches!(results.cache, ConnectionStatus::Disabled));
    }
}