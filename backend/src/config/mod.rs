pub mod encryption;
pub mod storage;
pub mod validation;
pub mod environment;
pub mod preferences;
pub mod service;
pub mod api_handlers;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;

/// Main application configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Database connection configuration
    pub database: DatabaseConfig,
    /// Firefly III API configuration
    pub api: ApiConfig,
    /// Redis cache configuration
    pub cache: CacheConfig,
    /// Server configuration
    pub server: ServerConfig,
    /// Security configuration
    pub security: SecurityConfig,
}

/// Database connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database connection URL (encrypted when stored)
    pub url: Option<String>,
    /// Maximum number of connections in the pool
    pub max_connections: u32,
    /// Connection timeout in seconds
    pub connection_timeout: u64,
    /// Whether database connection is enabled
    pub enabled: bool,
}

/// Firefly III API configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    /// Base URL for Firefly III API
    pub base_url: Option<String>,
    /// API token (encrypted when stored)
    pub token: Option<String>,
    /// Request timeout in seconds
    pub timeout: u64,
    /// Maximum number of retries
    pub max_retries: u32,
    /// Whether API connection is enabled
    pub enabled: bool,
}

/// Redis cache configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    /// Redis connection URL (encrypted when stored)
    pub url: String,
    /// Default TTL for cached items in seconds
    pub default_ttl: u64,
    /// Maximum number of connections in the pool
    pub max_connections: u32,
    /// Whether caching is enabled
    pub enabled: bool,
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server bind address
    pub host: String,
    /// Server port
    pub port: u16,
    /// Request timeout in seconds
    pub request_timeout: u64,
    /// Maximum request body size in bytes
    pub max_body_size: usize,
}

/// Security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// Encryption key for sensitive data (derived from environment)
    #[serde(skip)]
    pub encryption_key: Option<Vec<u8>>,
    /// Session timeout in seconds
    pub session_timeout: u64,
    /// Whether to use HTTPS only
    pub https_only: bool,
    /// CORS allowed origins
    pub cors_origins: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database: DatabaseConfig::default(),
            api: ApiConfig::default(),
            cache: CacheConfig::default(),
            server: ServerConfig::default(),
            security: SecurityConfig::default(),
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: None,
            max_connections: 10,
            connection_timeout: 30,
            enabled: false,
        }
    }
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            token: None,
            timeout: 30,
            max_retries: 3,
            enabled: false,
        }
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            url: "redis://localhost:6379".to_string(),
            default_ttl: 3600, // 1 hour
            max_connections: 10,
            enabled: false,
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            request_timeout: 30,
            max_body_size: 1024 * 1024, // 1MB
        }
    }
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            encryption_key: None,
            session_timeout: 3600, // 1 hour
            https_only: false,
            cors_origins: vec!["*".to_string()],
        }
    }
}

/// Configuration manager for loading, validating, and storing configuration
pub struct ConfigManager {
    config: AppConfig,
    storage: storage::ConfigStorage,
}

impl ConfigManager {
    /// Create a new configuration manager
    pub async fn new() -> Result<Self> {
        let mut config = AppConfig::default();
        
        // Load configuration from environment variables
        environment::load_from_env(&mut config)?;
        
        // Initialize storage
        let storage = storage::ConfigStorage::new().await?;
        
        // Load any persisted configuration
        if let Ok(stored_config) = storage.load_config().await {
            // Merge stored config with environment config
            // Environment variables take precedence
            config = merge_configs(stored_config, config);
        }
        
        // Validate the final configuration
        validation::validate_config(&config)?;
        
        Ok(Self { config, storage })
    }
    
    /// Get the current configuration
    pub fn get_config(&self) -> &AppConfig {
        &self.config
    }
    
    /// Update configuration and persist it
    pub async fn update_config(&mut self, new_config: AppConfig) -> Result<()> {
        // Validate the new configuration
        validation::validate_config(&new_config)?;
        
        // Store the configuration
        self.storage.save_config(&new_config).await?;
        
        // Update in-memory configuration
        self.config = new_config;
        
        Ok(())
    }
    
    /// Test database connection with current configuration
    pub async fn test_database_connection(&self) -> Result<bool> {
        if !self.config.database.enabled || self.config.database.url.is_none() {
            return Ok(false);
        }
        
        // This would be implemented with actual database connection testing
        // For now, return a placeholder
        Ok(true)
    }
    
    /// Test API connection with current configuration
    pub async fn test_api_connection(&self) -> Result<bool> {
        if !self.config.api.enabled || self.config.api.base_url.is_none() {
            return Ok(false);
        }
        
        // This would be implemented with actual API connection testing
        // For now, return a placeholder
        Ok(true)
    }
}

/// Merge two configurations, with the second taking precedence
fn merge_configs(base: AppConfig, override_config: AppConfig) -> AppConfig {
    AppConfig {
        database: DatabaseConfig {
            url: override_config.database.url.or(base.database.url),
            max_connections: if override_config.database.max_connections != DatabaseConfig::default().max_connections {
                override_config.database.max_connections
            } else {
                base.database.max_connections
            },
            connection_timeout: if override_config.database.connection_timeout != DatabaseConfig::default().connection_timeout {
                override_config.database.connection_timeout
            } else {
                base.database.connection_timeout
            },
            enabled: override_config.database.enabled || base.database.enabled,
        },
        api: ApiConfig {
            base_url: override_config.api.base_url.or(base.api.base_url),
            token: override_config.api.token.or(base.api.token),
            timeout: if override_config.api.timeout != ApiConfig::default().timeout {
                override_config.api.timeout
            } else {
                base.api.timeout
            },
            max_retries: if override_config.api.max_retries != ApiConfig::default().max_retries {
                override_config.api.max_retries
            } else {
                base.api.max_retries
            },
            enabled: override_config.api.enabled || base.api.enabled,
        },
        cache: CacheConfig {
            url: if override_config.cache.url != CacheConfig::default().url {
                override_config.cache.url
            } else {
                base.cache.url
            },
            default_ttl: if override_config.cache.default_ttl != CacheConfig::default().default_ttl {
                override_config.cache.default_ttl
            } else {
                base.cache.default_ttl
            },
            max_connections: if override_config.cache.max_connections != CacheConfig::default().max_connections {
                override_config.cache.max_connections
            } else {
                base.cache.max_connections
            },
            enabled: override_config.cache.enabled || base.cache.enabled,
        },
        server: override_config.server,
        security: SecurityConfig {
            encryption_key: override_config.security.encryption_key.or(base.security.encryption_key),
            session_timeout: if override_config.security.session_timeout != SecurityConfig::default().session_timeout {
                override_config.security.session_timeout
            } else {
                base.security.session_timeout
            },
            https_only: override_config.security.https_only || base.security.https_only,
            cors_origins: if !override_config.security.cors_origins.is_empty() {
                override_config.security.cors_origins
            } else {
                base.security.cors_origins
            },
        },
    }
}