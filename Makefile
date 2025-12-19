.PHONY: help dev build test clean lint format

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Targets:'
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  %-15s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

dev: ## Start development environment
	docker-compose -f docker-compose.dev.yml up

build: ## Build production containers
	docker-compose build

test: ## Run all tests
	cargo test
	cd frontend && npm test

clean: ## Clean build artifacts
	cargo clean
	cd frontend && rm -rf dist node_modules
	docker-compose down -v
	docker system prune -f

lint: ## Run linters
	cargo clippy -- -D warnings
	cd frontend && npm run lint

format: ## Format code
	cargo fmt
	cd frontend && npx prettier --write src/

install: ## Install dependencies
	cd frontend && npm install

backend-dev: ## Run backend in development mode
	cargo watch -x "run --bin firefly-reporting-backend"

frontend-dev: ## Run frontend in development mode
	cd frontend && npm run dev

logs: ## Show container logs
	docker-compose logs -f

stop: ## Stop all services
	docker-compose down

restart: ## Restart all services
	docker-compose restart