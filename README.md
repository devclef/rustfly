# Firefly III Reporting Application

A containerized web application that provides enhanced financial reporting and visualization capabilities for Firefly III users.

## Architecture

- **Backend**: Rust-based service using Axum web framework
- **Frontend**: React/TypeScript application with Vite
- **Database**: Integrates with Firefly III PostgreSQL/MySQL database
- **Cache**: Redis for performance optimization
- **Deployment**: Docker containers with Kubernetes support

## Quick Start

### Prerequisites

- Docker and Docker Compose
- Rust 1.75+ (for local development)
- Node.js 18+ (for local development)

### Development Setup

1. Clone the repository and navigate to the project directory

2. Copy the environment configuration:
   ```bash
   cp .env.example .env
   ```

3. Start the development environment:
   ```bash
   docker-compose -f docker-compose.dev.yml up
   ```

4. Access the application:
   - Frontend: http://localhost:3000
   - Backend API: http://localhost:8080
   - Redis: localhost:6379
   - PostgreSQL: localhost:5432

### Production Deployment

1. Build and start all services:
   ```bash
   docker-compose up -d
   ```

2. The application will be available at:
   - Frontend: http://localhost:3000
   - Backend API: http://localhost:8080

## Development

### Backend Development

```bash
# Run backend locally
cd backend
cargo run

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy
```

### Frontend Development

```bash
# Install dependencies
cd frontend
npm install

# Start development server
npm run dev

# Run tests
npm test

# Build for production
npm run build

# Lint code
npm run lint
```

## Configuration

The application can be configured through environment variables:

- `DATABASE_URL`: Direct connection to Firefly III database (optional)
- `API_URL`: Firefly III API endpoint (optional)
- `API_TOKEN`: Firefly III API token (optional)
- `REDIS_URL`: Redis connection string
- `BASE_CURRENCY`: Default currency for reports
- `CACHE_TTL_SECONDS`: Cache time-to-live in seconds

## Features

- **Net Worth Tracking**: Interactive graphs showing financial progress over time
- **Account Selection**: Flexible filtering of accounts for customized reports
- **Multiple Report Types**: Income vs expenses, category breakdowns, balance history
- **Multi-Currency Support**: Automatic currency conversion with exchange rates
- **Export Functionality**: PDF and CSV export for all reports
- **Responsive Design**: Optimized for desktop and mobile devices

## API Endpoints

- `GET /health` - Health check endpoint
- `GET /api/reports/networth` - Net worth report data
- `GET /api/reports/income-expenses` - Income vs expenses report
- `GET /api/reports/categories` - Category breakdown report
- `GET /api/reports/balance-history` - Account balance history
- `GET /api/accounts` - Account listing and management
- `GET /api/config` - Configuration management

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass
6. Submit a pull request

## License

This project is licensed under the MIT License.