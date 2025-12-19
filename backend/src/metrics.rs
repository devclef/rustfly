use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Simple metrics collector for Prometheus
#[derive(Clone)]
pub struct MetricsCollector {
    start_time: SystemTime,
    http_requests_total: Arc<AtomicU64>,
    http_requests_success: Arc<AtomicU64>,
    http_requests_error: Arc<AtomicU64>,
    cache_hits: Arc<AtomicU64>,
    cache_misses: Arc<AtomicU64>,
    report_generation_total: Arc<AtomicU64>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            start_time: SystemTime::now(),
            http_requests_total: Arc::new(AtomicU64::new(0)),
            http_requests_success: Arc::new(AtomicU64::new(0)),
            http_requests_error: Arc::new(AtomicU64::new(0)),
            cache_hits: Arc::new(AtomicU64::new(0)),
            cache_misses: Arc::new(AtomicU64::new(0)),
            report_generation_total: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn increment_http_requests(&self) {
        self.http_requests_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_http_success(&self) {
        self.http_requests_success.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_http_error(&self) {
        self.http_requests_error.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_cache_hit(&self) {
        self.cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_cache_miss(&self) {
        self.cache_misses.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_report_generation(&self) {
        self.report_generation_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get_uptime_seconds(&self) -> u64 {
        self.start_time
            .elapsed()
            .unwrap_or_default()
            .as_secs()
    }

    /// Generate Prometheus-formatted metrics
    pub fn generate_prometheus_metrics(&self, cache_available: bool, data_source_available: bool) -> String {
        let uptime = self.get_uptime_seconds();
        let http_total = self.http_requests_total.load(Ordering::Relaxed);
        let http_success = self.http_requests_success.load(Ordering::Relaxed);
        let http_error = self.http_requests_error.load(Ordering::Relaxed);
        let cache_hits = self.cache_hits.load(Ordering::Relaxed);
        let cache_misses = self.cache_misses.load(Ordering::Relaxed);
        let reports = self.report_generation_total.load(Ordering::Relaxed);

        format!(
            r#"# HELP firefly_reporting_info Application information
# TYPE firefly_reporting_info gauge
firefly_reporting_info{{version="0.1.0",build="release"}} 1

# HELP firefly_reporting_uptime_seconds Application uptime in seconds
# TYPE firefly_reporting_uptime_seconds counter
firefly_reporting_uptime_seconds {}

# HELP firefly_reporting_http_requests_total Total HTTP requests
# TYPE firefly_reporting_http_requests_total counter
firefly_reporting_http_requests_total {}

# HELP firefly_reporting_http_requests_success Successful HTTP requests
# TYPE firefly_reporting_http_requests_success counter
firefly_reporting_http_requests_success {}

# HELP firefly_reporting_http_requests_error Failed HTTP requests
# TYPE firefly_reporting_http_requests_error counter
firefly_reporting_http_requests_error {}

# HELP firefly_reporting_cache_hits Cache hits
# TYPE firefly_reporting_cache_hits counter
firefly_reporting_cache_hits {}

# HELP firefly_reporting_cache_misses Cache misses
# TYPE firefly_reporting_cache_misses counter
firefly_reporting_cache_misses {}

# HELP firefly_reporting_cache_status Cache availability status (1=available, 0=unavailable)
# TYPE firefly_reporting_cache_status gauge
firefly_reporting_cache_status {}

# HELP firefly_reporting_data_source_status Data source availability status (1=available, 0=unavailable)
# TYPE firefly_reporting_data_source_status gauge
firefly_reporting_data_source_status {}

# HELP firefly_reporting_report_generation_total Total reports generated
# TYPE firefly_reporting_report_generation_total counter
firefly_reporting_report_generation_total {}

# HELP firefly_reporting_build_info Build information
# TYPE firefly_reporting_build_info gauge
firefly_reporting_build_info{{version="0.1.0",rustc_version="unknown"}} 1
"#,
            uptime,
            http_total,
            http_success,
            http_error,
            cache_hits,
            cache_misses,
            if cache_available { 1 } else { 0 },
            if data_source_available { 1 } else { 0 },
            reports
        )
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_collector() {
        let collector = MetricsCollector::new();
        
        collector.increment_http_requests();
        collector.increment_http_success();
        collector.increment_cache_hit();
        
        assert_eq!(collector.http_requests_total.load(Ordering::Relaxed), 1);
        assert_eq!(collector.http_requests_success.load(Ordering::Relaxed), 1);
        assert_eq!(collector.cache_hits.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn test_prometheus_format() {
        let collector = MetricsCollector::new();
        let metrics = collector.generate_prometheus_metrics(true, true);
        
        assert!(metrics.contains("firefly_reporting_info"));
        assert!(metrics.contains("firefly_reporting_uptime_seconds"));
        assert!(metrics.contains("firefly_reporting_cache_status 1"));
    }
}
