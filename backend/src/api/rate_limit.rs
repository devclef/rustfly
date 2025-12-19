use std::time::{Duration, Instant};
use tokio::time::sleep;
use tracing::{debug, warn};

#[derive(Debug, Clone)]
pub struct RateLimiter {
    requests_per_minute: u32,
    requests: Vec<Instant>,
    min_interval: Duration,
}

impl RateLimiter {
    /// Create a new rate limiter
    /// 
    /// # Arguments
    /// * `requests_per_minute` - Maximum number of requests allowed per minute
    pub fn new(requests_per_minute: u32) -> Self {
        let min_interval = if requests_per_minute > 0 {
            Duration::from_millis(60_000 / requests_per_minute as u64)
        } else {
            Duration::from_secs(1) // Default to 1 second if invalid
        };

        Self {
            requests_per_minute,
            requests: Vec::new(),
            min_interval,
        }
    }

    /// Wait if necessary to respect rate limits, then record the request
    pub async fn acquire(&mut self) {
        let now = Instant::now();
        
        // Clean up old requests (older than 1 minute)
        let one_minute_ago = now - Duration::from_secs(60);
        self.requests.retain(|&request_time| request_time > one_minute_ago);

        // Check if we need to wait
        if self.requests.len() >= self.requests_per_minute as usize {
            if let Some(&oldest_request) = self.requests.first() {
                let wait_until = oldest_request + Duration::from_secs(60);
                if wait_until > now {
                    let wait_duration = wait_until - now;
                    warn!(
                        "Rate limit reached, waiting {:?} before next request",
                        wait_duration
                    );
                    sleep(wait_duration).await;
                }
            }
        }

        // Ensure minimum interval between requests
        if let Some(&last_request) = self.requests.last() {
            let time_since_last = now - last_request;
            if time_since_last < self.min_interval {
                let wait_duration = self.min_interval - time_since_last;
                debug!("Enforcing minimum interval, waiting {:?}", wait_duration);
                sleep(wait_duration).await;
            }
        }

        // Record this request
        self.requests.push(Instant::now());
    }

    /// Check if a request can be made without waiting
    pub fn can_make_request(&self) -> bool {
        let now = Instant::now();
        let one_minute_ago = now - Duration::from_secs(60);
        
        let recent_requests = self.requests.iter()
            .filter(|&&request_time| request_time > one_minute_ago)
            .count();

        recent_requests < self.requests_per_minute as usize
    }

    /// Get the current request count in the last minute
    pub fn current_request_count(&self) -> usize {
        let now = Instant::now();
        let one_minute_ago = now - Duration::from_secs(60);
        
        self.requests.iter()
            .filter(|&&request_time| request_time > one_minute_ago)
            .count()
    }

    /// Get the time until the next request can be made
    pub fn time_until_next_request(&self) -> Option<Duration> {
        let now = Instant::now();
        
        // Check minimum interval constraint
        if let Some(&last_request) = self.requests.last() {
            let time_since_last = now - last_request;
            if time_since_last < self.min_interval {
                return Some(self.min_interval - time_since_last);
            }
        }

        // Check rate limit constraint
        let one_minute_ago = now - Duration::from_secs(60);
        let recent_requests: Vec<_> = self.requests.iter()
            .filter(|&&request_time| request_time > one_minute_ago)
            .collect();

        if recent_requests.len() >= self.requests_per_minute as usize {
            if let Some(&&oldest_request) = recent_requests.first() {
                let wait_until = oldest_request + Duration::from_secs(60);
                if wait_until > now {
                    return Some(wait_until - now);
                }
            }
        }

        None
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        // Default to 60 requests per minute (1 per second)
        Self::new(60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, Duration};

    #[tokio::test]
    async fn test_rate_limiter_creation() {
        let limiter = RateLimiter::new(60);
        assert_eq!(limiter.requests_per_minute, 60);
        assert_eq!(limiter.min_interval, Duration::from_millis(1000));
        assert!(limiter.can_make_request());
    }

    #[tokio::test]
    async fn test_rate_limiter_default() {
        let limiter = RateLimiter::default();
        assert_eq!(limiter.requests_per_minute, 60);
        assert!(limiter.can_make_request());
    }

    #[tokio::test]
    async fn test_can_make_request() {
        let mut limiter = RateLimiter::new(2); // 2 requests per minute
        
        assert!(limiter.can_make_request());
        limiter.acquire().await;
        
        assert!(limiter.can_make_request());
        limiter.acquire().await;
        
        // Should not be able to make more requests
        assert!(!limiter.can_make_request());
    }

    #[tokio::test]
    async fn test_current_request_count() {
        let mut limiter = RateLimiter::new(10);
        
        assert_eq!(limiter.current_request_count(), 0);
        
        limiter.acquire().await;
        assert_eq!(limiter.current_request_count(), 1);
        
        limiter.acquire().await;
        assert_eq!(limiter.current_request_count(), 2);
    }

    #[test]
    fn test_time_until_next_request() {
        let limiter = RateLimiter::new(60);
        
        // Should be able to make request immediately
        assert!(limiter.time_until_next_request().is_none());
    }

    #[tokio::test]
    async fn test_minimum_interval() {
        let mut limiter = RateLimiter::new(120); // 2 requests per second
        
        let start = Instant::now();
        limiter.acquire().await;
        limiter.acquire().await; // This should wait for minimum interval
        let elapsed = start.elapsed();
        
        // Should have waited at least the minimum interval
        assert!(elapsed >= Duration::from_millis(450)); // Allow some tolerance
    }
}