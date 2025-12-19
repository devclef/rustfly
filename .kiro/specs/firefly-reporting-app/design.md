# Design Document

## Overview

The Firefly III Reporting Application is a containerized web application that provides enhanced financial reporting and visualization capabilities for Firefly III users. The system consists of a Rust-based backend service that integrates with Firefly III through either direct database access or REST API, and a modern web frontend optimized for interactive financial data visualization.

The application follows a microservices architecture pattern with clear separation of concerns, enabling independent scaling and maintenance of components. The backend handles data processing, caching, and API operations, while the frontend focuses on user experience and data visualization.

## Architecture

### High-Level Architecture

```mermaid
graph TB
    subgraph "User Interface"
        FE[Frontend Application<br/>React/TypeScript]
    end
    
    subgraph "Backend Services"
        API[REST API Layer<br/>Axum/Rust]
        BL[Business Logic<br/>Report Generation]
        DA[Data Access Layer<br/>Database/API Client]
        CACHE[Redis Cache]
    end
    
    subgraph "External Systems"
        FFDB[(Firefly III Database<br/>PostgreSQL/MySQL)]
        FFAPI[Firefly III API<br/>REST Endpoints]
    end
    
    subgraph "Infrastructure"
        DOCKER[Docker Container]
        K8S[Kubernetes Deployment]
    end
    
    FE --> API
    API --> BL
    BL --> DA
    BL --> CACHE
    DA --> FFDB
    DA --> FFAPI
    
    DOCKER --> K8S
```

### Component Architecture

The system is organized into distinct layers:

1. **Presentation Layer**: React-based frontend with TypeScript for type safety
2. **API Layer**: Rust web server using Axum framework for high-performance HTTP handling
3. **Business Logic Layer**: Core reporting and calculation logic
4. **Data Access Layer**: Abstracted interface supporting both database and API access
5. **Caching Layer**: Redis for performance optimization
6. **Infrastructure Layer**: Docker containerization with Kubernetes orchestration

## Components and Interfaces

### Backend Components

#### API Server (Rust/Axum)
- **Purpose**: HTTP request handling and response formatting
- **Responsibilities**: Authentication, request validation, response serialization
- **Interfaces**: 
  - REST endpoints for report generation
  - WebSocket connections for real-time updates
  - Health check endpoints for Kubernetes

#### Report Engine
- **Purpose**: Core business logic for financial calculations and report generation
- **Responsibilities**: Net worth calculations, account filtering, currency conversion
- **Interfaces**:
  - `ReportGenerator` trait for different report types
  - `AccountFilter` for account selection logic
  - `CurrencyConverter` for multi-currency support

#### Data Access Layer
- **Purpose**: Abstracted data retrieval from Firefly III
- **Responsibilities**: Database queries, API calls, data transformation
- **Interfaces**:
  - `DataSource` trait with implementations for database and API access
  - `TransactionRepository` for transaction data
  - `AccountRepository` for account information

#### Cache Manager
- **Purpose**: Performance optimization through intelligent caching
- **Responsibilities**: Cache invalidation, data freshness management
- **Interfaces**:
  - `CacheProvider` trait for different cache backends
  - TTL management for different data types

### Frontend Components

#### Dashboard Component
- **Purpose**: Main application interface and navigation
- **Responsibilities**: Layout management, route handling, global state
- **Technology**: React with Context API for state management

#### Report Visualization Components
- **Purpose**: Interactive charts and graphs for financial data
- **Responsibilities**: Data rendering, user interactions, export functionality
- **Technology**: Chart.js or D3.js for advanced visualizations

#### Account Selection Component
- **Purpose**: Interface for choosing accounts to include in reports
- **Responsibilities**: Account tree display, selection persistence, filtering
- **Technology**: React with custom tree component

#### Configuration Component
- **Purpose**: Application settings and Firefly III connection management
- **Responsibilities**: Connection testing, credential management, preferences
- **Technology**: React forms with validation

## Data Models

### Core Data Structures

```rust
// Account representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub account_type: AccountType,
    pub currency_code: String,
    pub current_balance: Decimal,
    pub include_net_worth: bool,
}

// Transaction data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: i64,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub currency_code: String,
    pub source_account_id: Option<i64>,
    pub destination_account_id: Option<i64>,
    pub category: Option<String>,
    pub description: String,
}

// Net worth calculation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthPoint {
    pub date: NaiveDate,
    pub value: Decimal,
    pub currency_code: String,
    pub account_breakdown: HashMap<i64, Decimal>,
}

// Report configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    pub selected_accounts: Vec<i64>,
    pub date_range: DateRange,
    pub base_currency: String,
    pub report_type: ReportType,
}
```

### Database Schema Considerations

The application will primarily read from Firefly III's existing schema but may require additional tables for:
- User preferences and account selections
- Cached calculation results
- Application configuration settings

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Based on the prework analysis, I'll focus on the most critical properties that provide unique validation value:

**Property 1: Net worth calculation accuracy**
*For any* set of accounts with assets and liabilities, the net worth calculation should equal the sum of all asset balances minus the sum of all liability balances
**Validates: Requirements 2.1**

**Property 2: Account selection filtering**
*For any* report generation with a subset of selected accounts, the resulting data should only include transactions and balances from those selected accounts
**Validates: Requirements 3.3**

**Property 3: Date range filtering consistency**
*For any* time period selection, all data points in the generated report should fall within the specified date range
**Validates: Requirements 2.3**

**Property 4: Currency conversion consistency**
*For any* multi-currency account set with valid exchange rates, converting all balances to a base currency and then calculating net worth should produce the same result regardless of the order of operations
**Validates: Requirements 2.4**

**Property 5: Data source fallback behavior**
*For any* configuration where database access is unavailable, the system should automatically use API access and produce equivalent results
**Validates: Requirements 1.4**

**Property 6: Cache consistency**
*For any* repeated data request within the cache TTL period, the cached result should be identical to a fresh calculation
**Validates: Requirements 6.3**

**Property 7: Configuration persistence round-trip**
*For any* valid account selection and report configuration, saving and then loading the configuration should restore the exact same settings
**Validates: Requirements 3.5**

**Property 8: Input validation security**
*For any* potentially malicious input string, the validation system should either sanitize it to safe content or reject it entirely
**Validates: Requirements 8.3**

**Property 9: Sensitive data encryption**
*For any* configuration containing sensitive information (passwords, API keys), the stored version should be encrypted and not readable as plain text
**Validates: Requirements 8.1**

## Error Handling

### Error Categories

1. **Connection Errors**: Database connectivity issues, API authentication failures
2. **Data Validation Errors**: Invalid account selections, malformed date ranges
3. **Calculation Errors**: Currency conversion failures, insufficient data
4. **System Errors**: Cache failures, resource exhaustion, timeout conditions

### Error Handling Strategy

- **Graceful Degradation**: When database access fails, automatically fall back to API access
- **User-Friendly Messages**: Convert technical errors into actionable user guidance
- **Retry Logic**: Implement exponential backoff for transient failures
- **Circuit Breaker**: Prevent cascade failures when external services are unavailable
- **Logging**: Comprehensive error logging without exposing sensitive data

### Error Response Format

```rust
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error_code: String,
    pub message: String,
    pub details: Option<String>,
    pub suggested_actions: Vec<String>,
    pub timestamp: DateTime<Utc>,
}
```

## Testing Strategy

### Dual Testing Approach

The application will use both unit testing and property-based testing to ensure comprehensive coverage:

**Unit Testing**:
- Specific examples demonstrating correct behavior
- Edge cases like empty account selections, invalid date ranges
- Integration points between components
- Error condition handling

**Property-Based Testing**:
- Universal properties that should hold across all inputs using QuickCheck for Rust
- Each property-based test will run a minimum of 100 iterations
- Tests will be tagged with comments referencing design document properties
- Format: `**Feature: firefly-reporting-app, Property {number}: {property_text}**`

### Testing Framework Selection

- **Backend (Rust)**: 
  - Unit tests: Built-in Rust testing framework with `cargo test`
  - Property-based tests: `quickcheck` crate for property-based testing
  - Integration tests: `testcontainers` for database testing
- **Frontend**: 
  - Unit tests: Jest with React Testing Library
  - Integration tests: Cypress for end-to-end testing
  - Visual regression: Chromatic for UI component testing

### Test Data Strategy

- **Synthetic Data Generation**: Create realistic but fake financial data for testing
- **Anonymized Sample Data**: Use anonymized real-world patterns for edge case discovery
- **Boundary Testing**: Test with extreme values (very large amounts, distant dates)
- **Multi-Currency Testing**: Ensure proper handling of various currency combinations

## Performance Considerations

### Backend Performance

- **Database Connection Pooling**: Maintain efficient connection pools to Firefly III database
- **Query Optimization**: Use indexed queries and avoid N+1 query problems
- **Caching Strategy**: Multi-level caching with Redis for computed results
- **Async Processing**: Use Rust's async/await for non-blocking I/O operations

### Frontend Performance

- **Code Splitting**: Lazy load report components to reduce initial bundle size
- **Data Virtualization**: Handle large datasets efficiently in tables and charts
- **Memoization**: Cache expensive calculations and component renders
- **Progressive Loading**: Show partial results while additional data loads

### Scalability Design

- **Stateless Backend**: Enable horizontal scaling of backend services
- **Database Read Replicas**: Distribute read load across multiple database instances
- **CDN Integration**: Serve static assets through content delivery networks
- **Resource Monitoring**: Implement metrics collection for performance monitoring

## Security Architecture

### Authentication & Authorization

- **API Key Management**: Secure storage and rotation of Firefly III API keys
- **Session Security**: Implement secure session tokens with appropriate expiration
- **Role-Based Access**: Support different user roles with varying permissions
- **Audit Logging**: Track all user actions for security monitoring

### Data Protection

- **Encryption at Rest**: Encrypt sensitive configuration data in storage
- **Encryption in Transit**: Use TLS 1.3 for all network communications
- **Input Sanitization**: Comprehensive validation of all user inputs
- **SQL Injection Prevention**: Use parameterized queries and ORM protection

### Infrastructure Security

- **Container Security**: Use minimal base images and security scanning
- **Network Policies**: Implement Kubernetes network policies for traffic control
- **Secrets Management**: Use Kubernetes secrets or external secret managers
- **Security Headers**: Implement appropriate HTTP security headers

## Deployment Architecture

### Container Strategy

```dockerfile
# Multi-stage build for optimal image size
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/firefly-reporting /usr/local/bin/
EXPOSE 8080
CMD ["firefly-reporting"]
```

### Kubernetes Deployment

- **Deployment**: Stateless application pods with rolling updates
- **Service**: ClusterIP service for internal communication
- **Ingress**: NGINX ingress controller for external access
- **ConfigMap**: Non-sensitive configuration management
- **Secret**: Secure storage of database credentials and API keys
- **PersistentVolume**: For cache storage and temporary data

### Monitoring & Observability

- **Health Checks**: Kubernetes liveness and readiness probes
- **Metrics**: Prometheus metrics for application performance
- **Logging**: Structured logging with correlation IDs
- **Tracing**: Distributed tracing for request flow analysis
- **Alerting**: Alert rules for critical system conditions

## Technology Stack

### Backend Technologies

- **Language**: Rust 1.70+ for performance and memory safety
- **Web Framework**: Axum for async HTTP handling
- **Database**: SQLx for type-safe database interactions
- **Caching**: Redis with async-redis client
- **Serialization**: Serde for JSON handling
- **Testing**: QuickCheck for property-based testing

### Frontend Technologies

- **Framework**: React 18 with TypeScript for type safety
- **Build Tool**: Vite for fast development and building
- **Styling**: Tailwind CSS for utility-first styling
- **Charts**: Chart.js or D3.js for advanced visualizations
- **State Management**: Zustand for lightweight state management
- **HTTP Client**: Axios with request/response interceptors

### Infrastructure Technologies

- **Containerization**: Docker with multi-stage builds
- **Orchestration**: Kubernetes with Helm charts
- **Reverse Proxy**: NGINX for load balancing and SSL termination
- **Monitoring**: Prometheus + Grafana for metrics and dashboards
- **Logging**: Fluentd for log aggregation and forwarding