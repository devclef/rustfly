use std::time::Duration;
use tokio::time::sleep;
use tracing::{debug, warn, error};
use reqwest::StatusCode;

#[derive(Debug, Clone)]
pub struct RetryConfig {
    pub max_attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
    pub backoff_multiplier: f64,
    pub jitter: bool,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay: Duration::from_millis(1000),
            max_delay: Duration::from_secs(30),
            backoff_multiplier: 2.0,
            jitter: true,
        }
    }
}

impl RetryConfig {
    pub fn new(max_attempts: u32) -> Self {
        Self {
            max_attempts,
            ..Default::default()
        }
    }

    pub fn with_delays(max_attempts: u32, base_delay: Duration, max_delay: Duration) -> Self {
        Self {
            max_attempts,
            base_delay,
            max_delay,
            ..Default::default()
        }
    }
}

#[derive(Debug)]
pub enum RetryDecision {
    Retry,
    Stop,
}

pub struct RetryHandler {
    config: RetryConfig,
}

impl RetryHandler {
    pub fn new(config: RetryConfig) -> Self {
        Self { config }
    }

    /// Execute a function with retry logic
    pub async fn execute<F, Fut, T, E>(&self, operation: F) -> Result<T, E>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = Result<T, E>>,
        E: std::fmt::Debug,
    {
        let mut attempt = 1;

        loop {
            debug!("Executing operation, attempt {}/{}", attempt, self.config.max_attempts);

            match operation().await {
                Ok(result) => {
                    if attempt > 1 {
                        debug!("Operation succeeded after {} attempts", attempt);
                    }
                    return Ok(result);
                }
                Err(error) => {
                    if attempt >= self.config.max_attempts {
                        error!("Operation failed after {} attempts: {:?}", attempt, error);
                        return Err(error);
                    }

                    let delay = self.calculate_delay(attempt);
                    warn!(
                        "Operation failed on attempt {}, retrying in {:?}: {:?}",
                        attempt, delay, error
                    );

                    sleep(delay).await;
                    attempt += 1;
                }
            }
        }
    }

    /// Determine if an HTTP status code should be retried
    pub fn should_retry_status(&self, status: StatusCode) -> RetryDecision {
        match status {
            // Retry on server errors
            StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT => RetryDecision::Retry,
            
            // Retry on rate limiting
            StatusCode::TOO_MANY_REQUESTS => RetryDecision::Retry,
            
            // Don't retry on client errors (except rate limiting)
            status if status.is_client_error() => RetryDecision::Stop,
            
            // Don't retry on successful responses
            status if status.is_success() => RetryDecision::Stop,
            
            // Retry on other server errors
            status if status.is_server_error() => RetryDecision::Retry,
            
            // Don't retry on informational or redirection responses
            _ => RetryDecision::Stop,
        }
    }

    /// Calculate the delay for the next retry attempt
    fn calculate_delay(&self, attempt: u32) -> Duration {
        let base_delay_ms = self.config.base_delay.as_millis() as f64;
        let multiplier = self.config.backoff_multiplier.powi((attempt - 1) as i32);
        let delay_ms = base_delay_ms * multiplier;

        let mut delay = Duration::from_millis(delay_ms as u64);

        // Cap at max delay
        if delay > self.config.max_delay {
            delay = self.config.max_delay;
        }

        // Add jitter if enabled
        if self.config.jitter {
            delay = self.add_jitter(delay);
        }

        delay
    }

    /// Add random jitter to prevent thundering herd
    fn add_jitter(&self, delay: Duration) -> Duration {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let jitter_factor = rng.gen_range(0.5..1.5); // ±50% jitter
        let jittered_ms = (delay.as_millis() as f64 * jitter_factor) as u64;
        Duration::from_millis(jittered_ms)
    }
}

impl Default for RetryHandler {
    fn default() -> Self {
        Self::new(RetryConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_retry_success_on_first_attempt() {
        let handler = RetryHandler::default();
        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        let result = handler.execute(|| async {
            counter_clone.fetch_add(1, Ordering::SeqCst);
            Ok::<i32, &'static str>(42)
        }).await;

        assert_eq!(result.unwrap(), 42);
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn test_retry_success_after_failures() {
        let config = RetryConfig {
            max_attempts: 3,
            base_delay: Duration::from_millis(10), // Short delay for testing
            ..Default::default()
        };
        let handler = RetryHandler::new(config);
        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        let result = handler.execute(|| async {
            let count = counter_clone.fetch_add(1, Ordering::SeqCst);
            if count < 2 {
                Err("temporary failure")
            } else {
                Ok(42)
            }
        }).await;

        assert_eq!(result.unwrap(), 42);
        assert_eq!(counter.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn test_retry_exhaustion() {
        let config = RetryConfig {
            max_attempts: 2,
            base_delay: Duration::from_millis(10),
            ..Default::default()
        };
        let handler = RetryHandler::new(config);
        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        let result = handler.execute(|| async {
            counter_clone.fetch_add(1, Ordering::SeqCst);
            Err::<i32, &'static str>("persistent failure")
        }).await;

        assert!(result.is_err());
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_should_retry_status() {
        let handler = RetryHandler::default();

        // Should retry server errors
        assert!(matches!(
            handler.should_retry_status(StatusCode::INTERNAL_SERVER_ERROR),
            RetryDecision::Retry
        ));
        assert!(matches!(
            handler.should_retry_status(StatusCode::BAD_GATEWAY),
            RetryDecision::Retry
        ));
        assert!(matches!(
            handler.should_retry_status(StatusCode::TOO_MANY_REQUESTS),
            RetryDecision::Retry
        ));

        // Should not retry client errors (except rate limiting)
        assert!(matches!(
            handler.should_retry_status(StatusCode::BAD_REQUEST),
            RetryDecision::Stop
        ));
        assert!(matches!(
            handler.should_retry_status(StatusCode::UNAUTHORIZED),
            RetryDecision::Stop
        ));
        assert!(matches!(
            handler.should_retry_status(StatusCode::NOT_FOUND),
            RetryDecision::Stop
        ));

        // Should not retry success
        assert!(matches!(
            handler.should_retry_status(StatusCode::OK),
            RetryDecision::Stop
        ));
    }

    #[test]
    fn test_calculate_delay() {
        let config = RetryConfig {
            base_delay: Duration::from_millis(1000),
            backoff_multiplier: 2.0,
            max_delay: Duration::from_secs(10),
            jitter: false, // Disable jitter for predictable testing
            ..Default::default()
        };
        let handler = RetryHandler::new(config);

        let delay1 = handler.calculate_delay(1);
        let delay2 = handler.calculate_delay(2);
        let delay3 = handler.calculate_delay(3);

        assert_eq!(delay1, Duration::from_millis(1000));
        assert_eq!(delay2, Duration::from_millis(2000));
        assert_eq!(delay3, Duration::from_millis(4000));
    }

    #[test]
    fn test_max_delay_cap() {
        let config = RetryConfig {
            base_delay: Duration::from_millis(1000),
            backoff_multiplier: 10.0, // Large multiplier
            max_delay: Duration::from_millis(2000), // Small max
            jitter: false,
            ..Default::default()
        };
        let handler = RetryHandler::new(config);

        let delay = handler.calculate_delay(5); // Would be very large without cap
        assert_eq!(delay, Duration::from_millis(2000));
    }
}