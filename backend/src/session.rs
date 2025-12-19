use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use anyhow::{anyhow, Result};

/// Session data structure
#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub created_at: Instant,
    pub last_accessed: Instant,
    pub expires_at: Instant,
    pub user_data: HashMap<String, String>,
}

impl Session {
    pub fn new(timeout_secs: u64) -> Self {
        let now = Instant::now();
        let timeout = Duration::from_secs(timeout_secs);
        
        Self {
            id: Uuid::new_v4().to_string(),
            created_at: now,
            last_accessed: now,
            expires_at: now + timeout,
            user_data: HashMap::new(),
        }
    }
    
    pub fn is_expired(&self) -> bool {
        Instant::now() > self.expires_at
    }
    
    pub fn refresh(&mut self, timeout_secs: u64) {
        let now = Instant::now();
        self.last_accessed = now;
        self.expires_at = now + Duration::from_secs(timeout_secs);
    }
    
    pub fn set_data(&mut self, key: String, value: String) {
        self.user_data.insert(key, value);
    }
    
    pub fn get_data(&self, key: &str) -> Option<&String> {
        self.user_data.get(key)
    }
}

/// In-memory session store
#[derive(Clone)]
pub struct SessionStore {
    sessions: Arc<Mutex<HashMap<String, Session>>>,
    default_timeout: u64,
}

impl SessionStore {
    pub fn new(default_timeout_secs: u64) -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            default_timeout: default_timeout_secs,
        }
    }
    
    /// Create a new session
    pub fn create_session(&self) -> Result<Session> {
        let session = Session::new(self.default_timeout);
        let session_id = session.id.clone();
        
        let mut sessions = self.sessions.lock()
            .map_err(|_| anyhow!("Failed to acquire session store lock"))?;
        
        sessions.insert(session_id, session.clone());
        Ok(session)
    }
    
    /// Get a session by ID
    pub fn get_session(&self, session_id: &str) -> Result<Option<Session>> {
        let mut sessions = self.sessions.lock()
            .map_err(|_| anyhow!("Failed to acquire session store lock"))?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            if session.is_expired() {
                sessions.remove(session_id);
                return Ok(None);
            }
            
            // Refresh session on access
            session.refresh(self.default_timeout);
            return Ok(Some(session.clone()));
        }
        
        Ok(None)
    }
    
    /// Update session data
    pub fn update_session(&self, session_id: &str, key: String, value: String) -> Result<bool> {
        let mut sessions = self.sessions.lock()
            .map_err(|_| anyhow!("Failed to acquire session store lock"))?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            if session.is_expired() {
                sessions.remove(session_id);
                return Ok(false);
            }
            
            session.set_data(key, value);
            session.refresh(self.default_timeout);
            return Ok(true);
        }
        
        Ok(false)
    }
    
    /// Delete a session
    pub fn delete_session(&self, session_id: &str) -> Result<bool> {
        let mut sessions = self.sessions.lock()
            .map_err(|_| anyhow!("Failed to acquire session store lock"))?;
        
        Ok(sessions.remove(session_id).is_some())
    }
    
    /// Clean up expired sessions
    pub fn cleanup_expired(&self) -> Result<usize> {
        let mut sessions = self.sessions.lock()
            .map_err(|_| anyhow!("Failed to acquire session store lock"))?;
        
        let initial_count = sessions.len();
        sessions.retain(|_, session| !session.is_expired());
        let final_count = sessions.len();
        
        Ok(initial_count - final_count)
    }
    
    /// Get session count for monitoring
    pub fn session_count(&self) -> Result<usize> {
        let sessions = self.sessions.lock()
            .map_err(|_| anyhow!("Failed to acquire session store lock"))?;
        
        Ok(sessions.len())
    }
}

/// Session middleware for Axum
use axum::{
    extract::{Request, State},
    http::{StatusCode, HeaderValue},
    middleware::Next,
    response::Response,
};

pub async fn session_middleware(
    State(session_store): State<SessionStore>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract session ID from cookie or header
    let session_id = extract_session_id(&request);
    
    // Get or create session
    let session = if let Some(id) = session_id {
        session_store.get_session(&id)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    } else {
        None
    };
    
    let session = match session {
        Some(s) => s,
        None => {
            // Create new session
            session_store.create_session()
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        }
    };
    
    // Add session to request extensions
    request.extensions_mut().insert(session.clone());
    
    // Process request
    let mut response = next.run(request).await;
    
    // Set session cookie in response
    let cookie_value = format!(
        "session_id={}; HttpOnly; Secure; SameSite=Strict; Max-Age={}",
        session.id,
        3600 // 1 hour
    );
    
    response.headers_mut().insert(
        "set-cookie",
        HeaderValue::from_str(&cookie_value)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    );
    
    Ok(response)
}

/// Extract session ID from request
fn extract_session_id(request: &Request) -> Option<String> {
    // Try to get from cookie header
    if let Some(cookie_header) = request.headers().get("cookie") {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let cookie = cookie.trim();
                if cookie.starts_with("session_id=") {
                    return Some(cookie[11..].to_string());
                }
            }
        }
    }
    
    // Try to get from custom header
    if let Some(session_header) = request.headers().get("x-session-id") {
        if let Ok(session_str) = session_header.to_str() {
            return Some(session_str.to_string());
        }
    }
    
    None
}

/// Helper to get session from request extensions
pub fn get_session_from_request(request: &Request) -> Option<&Session> {
    request.extensions().get::<Session>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;
    
    #[test]
    fn test_session_creation() {
        let session = Session::new(3600);
        assert!(!session.id.is_empty());
        assert!(!session.is_expired());
    }
    
    #[test]
    fn test_session_expiration() {
        let mut session = Session::new(1); // 1 second timeout
        assert!(!session.is_expired());
        
        thread::sleep(Duration::from_secs(2));
        assert!(session.is_expired());
    }
    
    #[test]
    fn test_session_refresh() {
        let mut session = Session::new(1);
        thread::sleep(Duration::from_millis(500));
        
        session.refresh(3600);
        assert!(!session.is_expired());
    }
    
    #[test]
    fn test_session_store() {
        let store = SessionStore::new(3600);
        
        // Create session
        let session = store.create_session().unwrap();
        let session_id = session.id.clone();
        
        // Retrieve session
        let retrieved = store.get_session(&session_id).unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, session_id);
        
        // Delete session
        assert!(store.delete_session(&session_id).unwrap());
        
        // Should not exist anymore
        let retrieved = store.get_session(&session_id).unwrap();
        assert!(retrieved.is_none());
    }
    
    #[test]
    fn test_session_cleanup() {
        let store = SessionStore::new(1); // 1 second timeout
        
        // Create some sessions
        let _session1 = store.create_session().unwrap();
        let _session2 = store.create_session().unwrap();
        
        assert_eq!(store.session_count().unwrap(), 2);
        
        // Wait for expiration
        thread::sleep(Duration::from_secs(2));
        
        // Cleanup expired sessions
        let cleaned = store.cleanup_expired().unwrap();
        assert_eq!(cleaned, 2);
        assert_eq!(store.session_count().unwrap(), 0);
    }
}