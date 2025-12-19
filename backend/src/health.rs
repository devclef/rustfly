use serde_json::{json, Value};

pub fn get_health_status() -> Value {
    json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now(),
        "version": "0.1.0"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status() {
        let status = get_health_status();
        assert_eq!(status["status"], "healthy");
        assert_eq!(status["version"], "0.1.0");
        assert!(status["timestamp"].is_string());
    }
}