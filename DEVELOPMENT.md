# Development Guide

## Project Structure

```
firefly-reporting-app/
├── backend/                 # Rust backend service
│   ├── src/
│   │   ├── main.rs         # Application entry point
│   │   ├── lib.rs          # Library exports
│   │   └── health.rs       # Health check module
│   └── Cargo.toml          # Backend dependencies
├── frontend/                # React frontend application
│   ├── src/
│   │   ├── main.tsx        # React entry point
│   │   ├── App.tsx         # Main application component
│   │   ├── components/     # React components
│   │   └── test/           # Test setup
│   ├── package.json        # Frontend dependencies
│   └── vite.config.ts      # Vite configuration
├── shared/                  # Shared Rust types and models
│   ├── src/
│   │   ├── lib.rs          # Library exports
│   │   ├── models.rs       # Data models
│   │   ├── types.rs        # Type definitions
│   │   └── errors.rs       # Error types
│   └── Cargo.toml          # Shared dependencies
├── Cargo.toml              # Workspace configuration
├── docker-compose.yml      # Production Docker setup
├── docker-compose.dev.yml  # Development Docker setup
└── Makefile                # Development commands
```

## Prerequisites

### Required Tools

- **Rust**: 1.75 or later
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- **Node.js**: 18 or later
  ```bash
  # Using nvm
  nvm install 18
  nvm use 18
  ```

- **Docker**: Latest version
  ```bash
  # Follow instructions at https://docs.docker.com/get-docker/
  ```

- **Docker Compose**: Latest version (usually included with Docker Desktop)

### Optional Tools

- **cargo-watch**: For automatic recompilation
  ```bash
  cargo install cargo-watch
  ```

- **rust-analyzer**: For IDE support

## Development Workflow

### Local Development (Without Docker)

#### Backend Development

1. Navigate to the project root:
   ```bash
   cd firefly-reporting-app
   ```

2. Run the backend:
   ```bash
   cargo run --bin firefly-reporting-backend
   ```

3. The backend will be available at `http://localhost:8080`

4. Run tests:
   ```bash
   cargo test
   ```

5. Format code:
   ```bash
   cargo fmt
   ```

6. Lint code:
   ```bash
   cargo clippy
   ```

#### Frontend Development

1. Navigate to the frontend directory:
   ```bash
   cd frontend
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

3. Start the development server:
   ```bash
   npm run dev
   ```

4. The frontend will be available at `http://localhost:3000`

5. Run tests:
   ```bash
   npm test
   ```

6. Build for production:
   ```bash
   npm run build
   ```

### Docker Development

#### Using Development Compose File

1. Start all services:
   ```bash
   docker-compose -f docker-compose.dev.yml up
   ```

2. Services will be available at:
   - Unified App: http://localhost:8080 (Serves both frontend and backend)
   - Redis: localhost:6379
   - PostgreSQL: localhost:5432

3. View logs:
   ```bash
   docker-compose -f docker-compose.dev.yml logs -f
   ```

4. Stop services:
   ```bash
   docker-compose -f docker-compose.dev.yml down
   ```

#### Using Production Compose File

1. Build and start:
   ```bash
   docker-compose up --build
   ```

2. Stop services:
   ```bash
   docker-compose down
   ```

### Using Makefile Commands

The project includes a Makefile with convenient commands:

```bash
make help          # Show all available commands
make dev           # Start development environment
make build         # Build production containers
make test          # Run all tests
make clean         # Clean build artifacts
make lint          # Run linters
make format        # Format code
make install       # Install frontend dependencies
make backend-dev   # Run backend in development mode
make frontend-dev  # Run frontend in development mode
make logs          # Show container logs
make stop          # Stop all services
make restart       # Restart all services
```

## Configuration

### Environment Variables

Create a `.env` file in the project root (copy from `.env.example`):

```bash
cp .env.example .env
```

Edit the `.env` file with your configuration:

```env
# Firefly III Database Connection
DATABASE_URL=postgresql://firefly:secret@localhost:5432/firefly

# Firefly III API Connection
API_URL=http://localhost:8080
API_TOKEN=your_firefly_api_token_here

# Redis Cache
REDIS_URL=redis://localhost:6379

# Application Configuration
RUST_LOG=info
BASE_CURRENCY=USD
CACHE_TTL_SECONDS=3600
```

## Testing

### Backend Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_health_status

# Run tests in a specific module
cargo test --lib
```

### Frontend Tests

```bash
cd frontend

# Run all tests
npm test

# Run tests in watch mode
npm run test:watch

# Run tests with coverage
npm run test:coverage
```

## Code Quality

### Rust

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Lint code
cargo clippy

# Lint with all warnings as errors
cargo clippy -- -D warnings

# Check code without building
cargo check
```

### TypeScript/React

```bash
cd frontend

# Lint code
npm run lint

# Type check
npx tsc --noEmit

# Format code (if prettier is configured)
npx prettier --write src/
```

## Troubleshooting

### Backend Issues

**Issue**: Compilation errors
```bash
# Clean and rebuild
cargo clean
cargo build
```

**Issue**: Port 8080 already in use
```bash
# Find and kill the process
lsof -ti:8080 | xargs kill -9
```

### Frontend Issues

**Issue**: Module not found errors
```bash
cd frontend
rm -rf node_modules package-lock.json
npm install
```

**Issue**: Port 3000 already in use
```bash
# Find and kill the process
lsof -ti:3000 | xargs kill -9
```

### Docker Issues

**Issue**: Container build failures
```bash
# Clean Docker cache
docker system prune -a
docker-compose build --no-cache
```

**Issue**: Permission errors
```bash
# Fix file permissions
sudo chown -R $USER:$USER .
```

## Next Steps

After setting up the development environment:

1. Review the requirements document: `.kiro/specs/firefly-reporting-app/requirements.md`
2. Review the design document: `.kiro/specs/firefly-reporting-app/design.md`
3. Check the task list: `.kiro/specs/firefly-reporting-app/tasks.md`
4. Start implementing features according to the task list

## Additional Resources

- [Rust Documentation](https://doc.rust-lang.org/)
- [Axum Documentation](https://docs.rs/axum/)
- [React Documentation](https://react.dev/)
- [Vite Documentation](https://vitejs.dev/)
- [Docker Documentation](https://docs.docker.com/)
- [Firefly III API Documentation](https://docs.firefly-iii.org/)
