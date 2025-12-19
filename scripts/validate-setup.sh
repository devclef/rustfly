#!/bin/bash

# Firefly III Reporting App - Setup Validation Script

set -e

echo "🔍 Validating Firefly III Reporting App Setup..."
echo "================================================"

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ] || [ ! -d "backend" ] || [ ! -d "frontend" ] || [ ! -d "shared" ]; then
    echo "❌ Error: Please run this script from the project root directory"
    exit 1
fi

echo "✅ Project structure looks correct"

# Check Rust installation
echo "🦀 Checking Rust installation..."
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    echo "✅ Rust found: $RUST_VERSION"
else
    echo "❌ Rust not found. Please install Rust: https://rustup.rs/"
    exit 1
fi

# Check Cargo workspace
echo "📦 Checking Cargo workspace..."
if cargo check --workspace &> /dev/null; then
    echo "✅ Cargo workspace compiles successfully"
else
    echo "❌ Cargo workspace compilation failed"
    exit 1
fi

# Check Node.js installation
echo "🟢 Checking Node.js installation..."
if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version)
    echo "✅ Node.js found: $NODE_VERSION"
else
    echo "❌ Node.js not found. Please install Node.js 18+: https://nodejs.org/"
    exit 1
fi

# Check npm installation
if command -v npm &> /dev/null; then
    NPM_VERSION=$(npm --version)
    echo "✅ npm found: $NPM_VERSION"
else
    echo "❌ npm not found. Please install npm"
    exit 1
fi

# Check Docker installation
echo "🐳 Checking Docker installation..."
if command -v docker &> /dev/null; then
    DOCKER_VERSION=$(docker --version)
    echo "✅ Docker found: $DOCKER_VERSION"
else
    echo "⚠️  Docker not found. Docker is optional but recommended for deployment"
fi

# Check Docker Compose installation
if command -v docker-compose &> /dev/null; then
    COMPOSE_VERSION=$(docker-compose --version)
    echo "✅ Docker Compose found: $COMPOSE_VERSION"
else
    echo "⚠️  Docker Compose not found. Docker Compose is optional but recommended"
fi

# Validate Docker Compose files
if command -v docker-compose &> /dev/null; then
    echo "🔧 Validating Docker Compose configuration..."
    if docker-compose config &> /dev/null; then
        echo "✅ Docker Compose configuration is valid"
    else
        echo "❌ Docker Compose configuration has errors"
        exit 1
    fi
fi

# Check frontend dependencies
echo "📱 Checking frontend setup..."
cd frontend
if [ -f "package.json" ]; then
    echo "✅ Frontend package.json found"
    if [ -d "node_modules" ]; then
        echo "✅ Frontend dependencies installed"
    else
        echo "⚠️  Frontend dependencies not installed. Run: cd frontend && npm install"
    fi
else
    echo "❌ Frontend package.json not found"
    exit 1
fi
cd ..

# Run basic tests
echo "🧪 Running basic tests..."
if cargo test --lib --quiet; then
    echo "✅ Backend tests pass"
else
    echo "❌ Backend tests failed"
    exit 1
fi

# Check if .env.example exists
if [ -f ".env.example" ]; then
    echo "✅ Environment configuration template found"
    if [ ! -f ".env" ]; then
        echo "⚠️  .env file not found. Copy .env.example to .env and configure as needed"
    else
        echo "✅ .env file found"
    fi
else
    echo "❌ .env.example not found"
    exit 1
fi

echo ""
echo "🎉 Setup validation completed successfully!"
echo ""
echo "Next steps:"
echo "1. Copy .env.example to .env and configure your Firefly III connection"
echo "2. Install frontend dependencies: cd frontend && npm install"
echo "3. Start development: make dev (or docker-compose -f docker-compose.dev.yml up)"
echo "4. Access the application:"
echo "   - Frontend: http://localhost:3000"
echo "   - Backend API: http://localhost:8080"
echo ""
echo "For more information, see DEVELOPMENT.md"