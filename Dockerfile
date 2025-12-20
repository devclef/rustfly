# Multi-stage build for the entire application
# Stage 1: Build the React frontend
FROM node:22-alpine AS frontend-builder
WORKDIR /app
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# Stage 2: Build the Rust backend
FROM rust:1.88 AS backend-builder

# Install system dependencies for building
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifests first for better caching
COPY Cargo.toml Cargo.lock ./
COPY backend/Cargo.toml ./backend/
COPY shared/Cargo.toml ./shared/

# Create dummy source files to cache dependencies
RUN mkdir -p backend/src shared/src && \
    echo "fn main() {}" > backend/src/main.rs && \
    echo "// dummy" > shared/src/lib.rs

# Build dependencies (this layer will be cached)
RUN cargo build --release --bin firefly-reporting-backend
RUN rm -rf backend/src shared/src

# Copy actual source code
COPY backend/src ./backend/src
COPY shared/src ./shared/src

# Touch entry points to ensure they're rebuilt
RUN touch backend/src/main.rs backend/src/lib.rs shared/src/lib.rs

# Build for release
RUN cargo build --release --bin firefly-reporting-backend

# Stage 3: Final runtime image
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# Create app user and home directory
RUN useradd -m -r -s /bin/false -u 1001 appuser

WORKDIR /app

# Create config directory
RUN mkdir -p /app/config && chown appuser:appuser /app/config

# Copy the binary from backend-builder
COPY --from=backend-builder /app/target/release/firefly-reporting-backend /usr/local/bin/firefly-reporting-backend

# Copy the frontend build from frontend-builder
COPY --from=frontend-builder /app/dist ./frontend/dist

# Change ownership
RUN chown -R appuser:appuser /app && \
    chown appuser:appuser /usr/local/bin/firefly-reporting-backend && \
    chmod +x /usr/local/bin/firefly-reporting-backend

# Set environment variables for configuration
ENV FIREFLY_REPORTING_CONFIG_PATH=/app/config/config.json \
    FIREFLY_REPORTING_PREFERENCES_PATH=/app/config/preferences.json

# Switch to non-root user
USER appuser

EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=30s --retries=3 \
    CMD curl -f http://localhost:8080/health/live || exit 1

# Labels
LABEL maintainer="firefly-reporting-team" \
      version="0.1.0" \
      description="Firefly III Reporting Unified Service"

CMD ["firefly-reporting-backend"]
