use super::{AppConfig, encryption::{EncryptionService, encrypt_optional, decrypt_optional}};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::{debug, info, warn};

/// Configuration storage that handles encrypted persistence
pub struct ConfigStorage {
    config_path: PathBuf,
    encryption_service: EncryptionService,
}

/// Stored configuration with encrypted sensitive fields
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredConfig {
    /// Database configuration with encrypted URL
    pub database: StoredDatabaseConfig,
    /// API configuration with encrypted token
    pub api: StoredApiConfig,
    /// Cache configuration with encrypted URL
    pub cache: StoredCacheConfig,
    /// Server configuration (not encrypted)
    pub server: super::ServerConfig,
    /// Security configuration (encryption key not stored)
    pub security: StoredSecurityConfig,
    /// Version for migration purposes
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredDatabaseConfig {
    pub url: Option<String>, // Encrypted
    pub max_connections: u32,
    pub connection_timeout: u64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredApiConfig {
    pub base_url: Option<String>, // Not encrypted (not sensitive)
    pub token: Option<String>, // Encrypted
    pub timeout: u64,
    pub max_retries: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredCacheConfig {
    pub url: String, // Encrypted if contains credentials
    pub default_ttl: u64,
    pub max_connections: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredSecurityConfig {
    pub session_timeout: u64,
    pub https_only: bool,
    pub cors_origins: Vec<String>,
}

impl ConfigStorage {
    /// Create a new configuration storage instance
    pub async fn new() -> Result<Self> {
        let config_path = get_config_path()?;
        let encryption_service = EncryptionService::new()?;
        
        // Ensure the config directory exists
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).await?;
        }
        
        Ok(Self {
            config_path,
            encryption_service,
        })
    }
    
    /// Load configuration from storage
    pub async fn load_config(&self) -> Result<AppConfig> {
        if !self.config_path.exists() {
            debug!("Configuration file does not exist: {:?}", self.config_path);
            return Ok(AppConfig::default());
        }
        
        info!("Loading configuration from: {:?}", self.config_path);
        
        let content = fs::read_to_string(&self.config_path).await?;
        let stored_config: StoredConfig = serde_json::from_str(&content)
            .map_err(|e| anyhow!("Failed to parse configuration file: {}", e))?;
        
        // Convert stored config to app config, decrypting sensitive fields
        self.stored_to_app_config(stored_config).await
    }
    
    /// Save configuration to storage
    pub async fn save_config(&self, config: &AppConfig) -> Result<()> {
        info!("Saving configuration to: {:?}", self.config_path);
        
        // Convert app config to stored config, encrypting sensitive fields
        let stored_config = self.app_to_stored_config(config).await?;
        
        let content = serde_json::to_string_pretty(&stored_config)
            .map_err(|e| anyhow!("Failed to serialize configuration: {}", e))?;
        
        // Write to a temporary file first, then rename for atomic operation
        let temp_path = self.config_path.with_extension("tmp");
        fs::write(&temp_path, content).await?;
        fs::rename(&temp_path, &self.config_path).await?;
        
        info!("Configuration saved successfully");
        Ok(())
    }
    
    /// Check if configuration file exists
    pub fn config_exists(&self) -> bool {
        self.config_path.exists()
    }
    
    /// Get the path to the configuration file
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }
    
    /// Convert stored config to app config (decrypt sensitive fields)
    async fn stored_to_app_config(&self, stored: StoredConfig) -> Result<AppConfig> {
        Ok(AppConfig {
            database: super::DatabaseConfig {
                url: decrypt_optional(&self.encryption_service, &stored.database.url)?,
                max_connections: stored.database.max_connections,
                connection_timeout: stored.database.connection_timeout,
                enabled: stored.database.enabled,
            },
            api: super::ApiConfig {
                base_url: stored.api.base_url,
                token: decrypt_optional(&self.encryption_service, &stored.api.token)?,
                timeout: stored.api.timeout,
                max_retries: stored.api.max_retries,
                enabled: stored.api.enabled,
            },
            cache: super::CacheConfig {
                url: self.decrypt_cache_url(&stored.cache.url)?,
                default_ttl: stored.cache.default_ttl,
                max_connections: stored.cache.max_connections,
                enabled: stored.cache.enabled,
            },
            server: stored.server,
            security: super::SecurityConfig {
                encryption_key: None, // Not stored, derived from environment
                session_timeout: stored.security.session_timeout,
                https_only: stored.security.https_only,
                cors_origins: stored.security.cors_origins,
            },
        })
    }
    
    /// Convert app config to stored config (encrypt sensitive fields)
    async fn app_to_stored_config(&self, config: &AppConfig) -> Result<StoredConfig> {
        Ok(StoredConfig {
            database: StoredDatabaseConfig {
                url: encrypt_optional(&self.encryption_service, &config.database.url)?,
                max_connections: config.database.max_connections,
                connection_timeout: config.database.connection_timeout,
                enabled: config.database.enabled,
            },
            api: StoredApiConfig {
                base_url: config.api.base_url.clone(),
                token: encrypt_optional(&self.encryption_service, &config.api.token)?,
                timeout: config.api.timeout,
                max_retries: config.api.max_retries,
                enabled: config.api.enabled,
            },
            cache: StoredCacheConfig {
                url: self.encrypt_cache_url(&config.cache.url)?,
                default_ttl: config.cache.default_ttl,
                max_connections: config.cache.max_connections,
                enabled: config.cache.enabled,
            },
            server: config.server.clone(),
            security: StoredSecurityConfig {
                session_timeout: config.security.session_timeout,
                https_only: config.security.https_only,
                cors_origins: config.security.cors_origins.clone(),
            },
            version: 1,
        })
    }
    
    /// Encrypt cache URL if it contains credentials
    fn encrypt_cache_url(&self, url: &str) -> Result<String> {
        // Check if URL contains credentials (password part)
        if url.contains('@') && (url.contains("redis://") || url.contains("rediss://")) {
            self.encryption_service.encrypt(url)
        } else {
            Ok(url.to_string())
        }
    }
    
    /// Decrypt cache URL if it's encrypted
    fn decrypt_cache_url(&self, url: &str) -> Result<String> {
        if EncryptionService::is_encrypted(url) {
            self.encryption_service.decrypt(url)
        } else {
            Ok(url.to_string())
        }
    }
}

/// Get the path to the configuration file
fn get_config_path() -> Result<PathBuf> {
    // Try environment variable first
    if let Ok(path) = std::env::var("FIREFLY_REPORTING_CONFIG_PATH") {
        return Ok(PathBuf::from(path));
    }
    
    // Try XDG config directory
    if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(xdg_config).join("firefly-reporting").join("config.json"));
    }
    
    // Try home directory
    if let Ok(home) = std::env::var("HOME") {
        return Ok(PathBuf::from(home).join(".config").join("firefly-reporting").join("config.json"));
    }
    
    // Fallback to current directory
    warn!("Could not determine config directory, using current directory");
    Ok(PathBuf::from("firefly-reporting-config.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[tokio::test]
    async fn test_config_storage_roundtrip() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("test_config.json");
        
        let mut storage = ConfigStorage::new().await.unwrap();
        storage.config_path = config_path;
        
        // Create a test configuration
        let mut config = AppConfig::default();
        config.database.url = Some("postgresql://user:pass@localhost/db".to_string());
        config.api.token = Some("secret_token_123".to_string());
        config.api.base_url = Some("https://firefly.example.com".to_string());
        
        // Save and load
        storage.save_config(&config).await.unwrap();
        let loaded_config = storage.load_config().await.unwrap();
        
        // Verify sensitive data is preserved
        assert_eq!(loaded_config.database.url, config.database.url);
        assert_eq!(loaded_config.api.token, config.api.token);
        assert_eq!(loaded_config.api.base_url, config.api.base_url);
        
        // Verify the stored file contains encrypted data
        let stored_content = fs::read_to_string(&storage.config_path).await.unwrap();
        assert!(!stored_content.contains("secret_token_123"));
        assert!(!stored_content.contains("user:pass"));
    }
    
    #[tokio::test]
    async fn test_nonexistent_config() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("nonexistent.json");
        
        let mut storage = ConfigStorage::new().await.unwrap();
        storage.config_path = config_path;
        
        let config = storage.load_config().await.unwrap();
        assert_eq!(config.database.url, None);
        assert_eq!(config.api.token, None);
    }
}