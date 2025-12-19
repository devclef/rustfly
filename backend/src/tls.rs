use anyhow::{anyhow, Result};
use std::path::Path;
use std::fs;

/// TLS configuration for HTTPS support
#[derive(Debug, Clone)]
pub struct TlsConfig {
    pub cert_path: String,
    pub key_path: String,
    pub enabled: bool,
}

impl Default for TlsConfig {
    fn default() -> Self {
        Self {
            cert_path: "certs/cert.pem".to_string(),
            key_path: "certs/key.pem".to_string(),
            enabled: false,
        }
    }
}

impl TlsConfig {
    /// Create TLS configuration from environment variables
    pub fn from_env() -> Self {
        Self {
            cert_path: std::env::var("TLS_CERT_PATH")
                .unwrap_or_else(|_| "certs/cert.pem".to_string()),
            key_path: std::env::var("TLS_KEY_PATH")
                .unwrap_or_else(|_| "certs/key.pem".to_string()),
            enabled: std::env::var("TLS_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
        }
    }
    
    /// Validate TLS configuration
    pub fn validate(&self) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        
        // Check if certificate file exists and is readable
        if !Path::new(&self.cert_path).exists() {
            return Err(anyhow!("TLS certificate file not found: {}", self.cert_path));
        }
        
        // Check if private key file exists and is readable
        if !Path::new(&self.key_path).exists() {
            return Err(anyhow!("TLS private key file not found: {}", self.key_path));
        }
        
        // Try to read the files to ensure they're accessible
        fs::read(&self.cert_path)
            .map_err(|e| anyhow!("Cannot read TLS certificate file: {}", e))?;
        
        fs::read(&self.key_path)
            .map_err(|e| anyhow!("Cannot read TLS private key file: {}", e))?;
        
        Ok(())
    }
    
    /// Check if TLS should be enabled (placeholder for now)
    pub fn should_use_tls(&self) -> bool {
        self.enabled && !cfg!(debug_assertions)
    }
}

/// Generate self-signed certificate for development
pub fn generate_self_signed_cert(cert_path: &str, key_path: &str) -> Result<()> {
    use rcgen::{Certificate, CertificateParams, DistinguishedName};
    
    // Create certificate parameters
    let mut params = CertificateParams::new(vec!["localhost".to_string()]);
    params.distinguished_name = DistinguishedName::new();
    params.distinguished_name.push(rcgen::DnType::CommonName, "Firefly Reporting");
    params.distinguished_name.push(rcgen::DnType::OrganizationName, "Development");
    
    // Generate certificate
    let cert = Certificate::from_params(params)
        .map_err(|e| anyhow!("Failed to generate certificate: {}", e))?;
    
    // Create certificate directory if it doesn't exist
    if let Some(parent) = Path::new(cert_path).parent() {
        fs::create_dir_all(parent)
            .map_err(|e| anyhow!("Failed to create certificate directory: {}", e))?;
    }
    
    // Write certificate and private key
    fs::write(cert_path, cert.serialize_pem()?)
        .map_err(|e| anyhow!("Failed to write certificate file: {}", e))?;
    
    fs::write(key_path, cert.serialize_private_key_pem())
        .map_err(|e| anyhow!("Failed to write private key file: {}", e))?;
    
    println!("Generated self-signed certificate:");
    println!("  Certificate: {}", cert_path);
    println!("  Private key: {}", key_path);
    println!("  WARNING: This is a self-signed certificate for development only!");
    
    Ok(())
}

/// HTTPS redirect middleware
use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

pub async fn https_redirect_middleware(
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check if request is already HTTPS
    let headers = request.headers();
    
    // Check X-Forwarded-Proto header (common in reverse proxy setups)
    if let Some(proto) = headers.get("x-forwarded-proto") {
        if proto == "https" {
            return Ok(next.run(request).await);
        }
    }
    
    // Check if running in development mode
    if cfg!(debug_assertions) {
        return Ok(next.run(request).await);
    }
    
    // In production, redirect HTTP to HTTPS
    let uri = request.uri();
    if uri.scheme_str() == Some("http") {
        let https_uri = format!("https://{}{}", 
            uri.authority().map(|a| a.as_str()).unwrap_or("localhost"),
            uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/")
        );
        
        return Ok(Redirect::permanent(&https_uri).into_response());
    }
    
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_tls_config_default() {
        let config = TlsConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.cert_path, "certs/cert.pem");
        assert_eq!(config.key_path, "certs/key.pem");
    }
    
    #[test]
    fn test_tls_config_validation_disabled() {
        let config = TlsConfig {
            enabled: false,
            ..Default::default()
        };
        
        // Should pass validation when disabled, even with missing files
        assert!(config.validate().is_ok());
    }
    
    #[test]
    fn test_tls_config_validation_missing_files() {
        let config = TlsConfig {
            enabled: true,
            cert_path: "nonexistent/cert.pem".to_string(),
            key_path: "nonexistent/key.pem".to_string(),
        };
        
        // Should fail validation when enabled with missing files
        assert!(config.validate().is_err());
    }
    
    #[test]
    fn test_generate_self_signed_cert() {
        let temp_dir = TempDir::new().unwrap();
        let cert_path = temp_dir.path().join("cert.pem");
        let key_path = temp_dir.path().join("key.pem");
        
        let result = generate_self_signed_cert(
            cert_path.to_str().unwrap(),
            key_path.to_str().unwrap()
        );
        
        assert!(result.is_ok());
        assert!(cert_path.exists());
        assert!(key_path.exists());
        
        // Verify files have content
        let cert_content = fs::read_to_string(&cert_path).unwrap();
        let key_content = fs::read_to_string(&key_path).unwrap();
        
        assert!(cert_content.contains("BEGIN CERTIFICATE"));
        assert!(key_content.contains("BEGIN PRIVATE KEY"));
    }
}