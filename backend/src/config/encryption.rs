use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use ring::digest;
use std::env;

/// Encryption service for sensitive configuration data
pub struct EncryptionService {
    cipher: Aes256Gcm,
}

impl EncryptionService {
    /// Create a new encryption service with a key derived from environment
    pub fn new() -> Result<Self> {
        let key = derive_encryption_key()?;
        let cipher = Aes256Gcm::new(&key);
        Ok(Self { cipher })
    }
    
    /// Create encryption service with a specific key
    pub fn with_key(key: &[u8; 32]) -> Self {
        let key = Key::<Aes256Gcm>::from_slice(key);
        let cipher = Aes256Gcm::new(key);
        Self { cipher }
    }
    
    /// Encrypt a string value
    pub fn encrypt(&self, plaintext: &str) -> Result<String> {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = self
            .cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|e| anyhow!("Encryption failed: {}", e))?;
        
        // Combine nonce and ciphertext for storage
        let mut encrypted_data = nonce.to_vec();
        encrypted_data.extend_from_slice(&ciphertext);
        
        // Encode as base64 for safe storage
        Ok(general_purpose::STANDARD.encode(encrypted_data))
    }
    
    /// Decrypt a string value
    pub fn decrypt(&self, encrypted_data: &str) -> Result<String> {
        // Decode from base64
        let encrypted_bytes = general_purpose::STANDARD
            .decode(encrypted_data)
            .map_err(|e| anyhow!("Invalid base64 encoding: {}", e))?;
        
        if encrypted_bytes.len() < 12 {
            return Err(anyhow!("Invalid encrypted data: too short"));
        }
        
        // Split nonce and ciphertext
        let (nonce_bytes, ciphertext) = encrypted_bytes.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);
        
        let plaintext = self
            .cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| anyhow!("Decryption failed: {}", e))?;
        
        String::from_utf8(plaintext)
            .map_err(|e| anyhow!("Invalid UTF-8 in decrypted data: {}", e))
    }
    
    /// Check if a string appears to be encrypted (base64 encoded with sufficient length)
    pub fn is_encrypted(data: &str) -> bool {
        if let Ok(decoded) = general_purpose::STANDARD.decode(data) {
            decoded.len() >= 12 // Minimum size for nonce + some ciphertext
        } else {
            false
        }
    }
}

/// Derive an encryption key from environment variables
fn derive_encryption_key() -> Result<Key<Aes256Gcm>> {
    // Try to get encryption key from environment
    let key_material = env::var("FIREFLY_REPORTING_ENCRYPTION_KEY")
        .or_else(|_| env::var("ENCRYPTION_KEY"))
        .unwrap_or_else(|_| {
            // If no key is provided, derive from hostname and a default salt
            // This is not ideal for production but provides basic protection
            let hostname = env::var("HOSTNAME").unwrap_or_else(|_| "localhost".to_string());
            format!("firefly-reporting-{}", hostname)
        });
    
    // Use SHA-256 to derive a 32-byte key
    let digest = digest::digest(&digest::SHA256, key_material.as_bytes());
    let key_bytes: [u8; 32] = digest.as_ref().try_into()
        .map_err(|_| anyhow!("Failed to derive encryption key"))?;
    
    Ok(*Key::<Aes256Gcm>::from_slice(&key_bytes))
}

/// Utility functions for encrypting/decrypting optional strings
pub fn encrypt_optional(service: &EncryptionService, value: &Option<String>) -> Result<Option<String>> {
    match value {
        Some(v) if !v.is_empty() => Ok(Some(service.encrypt(v)?)),
        _ => Ok(None),
    }
}

pub fn decrypt_optional(service: &EncryptionService, value: &Option<String>) -> Result<Option<String>> {
    match value {
        Some(v) if EncryptionService::is_encrypted(v) => Ok(Some(service.decrypt(v)?)),
        Some(v) => Ok(Some(v.clone())), // Already decrypted or plain text
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encryption_roundtrip() {
        let service = EncryptionService::with_key(&[0u8; 32]);
        let plaintext = "sensitive_password_123";
        
        let encrypted = service.encrypt(plaintext).unwrap();
        assert_ne!(encrypted, plaintext);
        assert!(EncryptionService::is_encrypted(&encrypted));
        
        let decrypted = service.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, plaintext);
    }
    
    #[test]
    fn test_is_encrypted_detection() {
        assert!(!EncryptionService::is_encrypted("plain_text"));
        assert!(!EncryptionService::is_encrypted(""));
        assert!(!EncryptionService::is_encrypted("short"));
        
        let service = EncryptionService::with_key(&[0u8; 32]);
        let encrypted = service.encrypt("test").unwrap();
        assert!(EncryptionService::is_encrypted(&encrypted));
    }
    
    #[test]
    fn test_optional_encryption() {
        let service = EncryptionService::with_key(&[0u8; 32]);
        
        // Test None
        assert_eq!(encrypt_optional(&service, &None).unwrap(), None);
        assert_eq!(decrypt_optional(&service, &None).unwrap(), None);
        
        // Test empty string
        let empty = Some("".to_string());
        assert_eq!(encrypt_optional(&service, &empty).unwrap(), None);
        
        // Test normal string
        let value = Some("test_value".to_string());
        let encrypted = encrypt_optional(&service, &value).unwrap().unwrap();
        let decrypted = decrypt_optional(&service, &Some(encrypted)).unwrap().unwrap();
        assert_eq!(decrypted, "test_value");
    }
}