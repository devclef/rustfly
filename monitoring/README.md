# Monitoring and Observability

This directory contains the monitoring and observability configuration for the Firefly Reporting Application.

## Components

### Prometheus
- **Purpose**: Metrics collection and storage
- **Port**: 9090
- **URL**: http://localhost:9090
- **Configuration**: `prometheus.yml`

### Grafana
- **Purpose**: Metrics visualization and dashboards
- **Port**: 3001
- **URL**: http://localhost:3001
- **Default Credentials**: admin/admin
- **Dashboards**: Pre-configured dashboard for Firefly Reporting metrics

### Loki
- **Purpose**: Log aggregation
- **Port**: 3100
- **Configuration**: `loki-config.yml`

### Promtail
- **Purpose**: Log shipping to Loki
- **Configuration**: `promtail-config.yml`

### Alertmanager
- **Purpose**: Alert routing and management
- **Port**: 9093
- **URL**: http://localhost:9093
- **Configuration**: `alertmanager.yml`

## Quick Start

### Start Monitoring Stack

```bash
make monitoring-up
```

Or with docker-compose:

```bash
docker-compose -f docker-compose.yml -f docker-compose.monitoring.yml up -d
```

### Access Dashboards

- **Grafana**: http://localhost:3001 (admin/admin)
- **Prometheus**: http://localhost:9090
- **Alertmanager**: http://localhost:9093

### View Logs

```bash
make monitoring-logs
```

## Metrics

The application exposes the following metrics at `/metrics`:

### Application Metrics
- `firefly_reporting_info` - Application information
- `firefly_reporting_uptime_seconds` - Application uptime
- `firefly_reporting_http_requests_total` - Total HTTP requests
- `firefly_reporting_http_requests_success` - Successful HTTP requests
- `firefly_reporting_http_requests_error` - Failed HTTP requests

### Cache Metrics
- `firefly_reporting_cache_hits` - Cache hits
- `firefly_reporting_cache_misses` - Cache misses
- `firefly_reporting_cache_status` - Cache availability (1=available, 0=unavailable)

### Data Source Metrics
- `firefly_reporting_data_source_status` - Data source availability (1=available, 0=unavailable)

### Report Metrics
- `firefly_reporting_report_generation_total` - Total reports generated

## Alerts

The following alerts are configured:

- **HighErrorRate**: Triggered when error rate exceeds 0.1 errors/second for 2 minutes
- **ServiceDown**: Triggered when the backend service is down for 1 minute
- **CacheUnavailable**: Triggered when Redis cache is unavailable for 5 minutes
- **DataSourceUnavailable**: Triggered when data source is unavailable for 5 minutes
- **HighMemoryUsage**: Triggered when memory usage exceeds 80% for 5 minutes
- **HighCPUUsage**: Triggered when CPU usage exceeds 80% for 5 minutes

## Structured Logging

The application uses structured JSON logging with the following fields:

- `timestamp` - ISO 8601 timestamp
- `level` - Log level (INFO, WARN, ERROR, etc.)
- `message` - Log message
- `correlation_id` - Request correlation ID for tracing
- `thread_id` - Thread identifier
- `target` - Source module

### Correlation IDs

Every HTTP request is assigned a correlation ID that can be used to trace the request through the system:

- Automatically generated if not provided
- Can be provided via `X-Correlation-ID` header
- Included in all log entries for that request
- Returned in response headers

## Kubernetes Monitoring

When deployed to Kubernetes, the application is configured for:

- **Prometheus Scraping**: Annotations for automatic discovery
- **Health Checks**: Liveness and readiness probes
- **Resource Monitoring**: CPU and memory metrics
- **Horizontal Pod Autoscaling**: Based on CPU and memory utilization

## Customization

### Adding Custom Metrics

1. Update `backend/src/metrics.rs` to add new metric counters
2. Increment metrics in your code
3. Update `generate_prometheus_metrics()` to expose the new metrics

### Adding Custom Alerts

1. Edit `monitoring/alert-rules.yml`
2. Add new alert rules following the Prometheus alerting syntax
3. Restart Prometheus to load the new rules

### Custom Dashboards

1. Create or modify dashboards in Grafana UI
2. Export the dashboard JSON
3. Save to `monitoring/grafana/dashboards/`
4. Restart Grafana to load the new dashboard

## Troubleshooting

### Metrics Not Appearing

1. Check that the backend is running: `curl http://localhost:8080/health`
2. Check metrics endpoint: `curl http://localhost:8080/metrics`
3. Check Prometheus targets: http://localhost:9090/targets

### Logs Not Appearing in Loki

1. Check Promtail is running: `docker-compose -f docker-compose.monitoring.yml ps promtail`
2. Check Promtail logs: `docker-compose -f docker-compose.monitoring.yml logs promtail`
3. Verify Loki is accessible: `curl http://localhost:3100/ready`

### Alerts Not Firing

1. Check Prometheus rules: http://localhost:9090/rules
2. Check Alertmanager: http://localhost:9093
3. Verify alert rules are loaded: `docker-compose -f docker-compose.monitoring.yml logs prometheus`

## Production Considerations

For production deployments:

1. **Secure Grafana**: Change default admin password
2. **Persistent Storage**: Use persistent volumes for Prometheus and Grafana data
3. **Alert Routing**: Configure proper alert receivers (email, Slack, PagerDuty)
4. **Retention**: Adjust Prometheus retention period based on storage capacity
5. **High Availability**: Deploy multiple Prometheus instances with federation
6. **External Storage**: Consider using remote storage for long-term metrics retention