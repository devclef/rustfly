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

# Docker-specific commands
docker-build: ## Build Docker images
	docker-compose build --no-cache

docker-up: ## Start production environment
	docker-compose up -d

docker-down: ## Stop and remove containers
	docker-compose down

docker-logs: ## Show Docker container logs
	docker-compose logs -f

docker-health: ## Check container health status
	docker-compose ps

docker-clean: ## Clean Docker resources
	docker-compose down -v --remove-orphans
	docker system prune -f
	docker volume prune -f

docker-rebuild: ## Rebuild and restart containers
	docker-compose down
	docker-compose build --no-cache
	docker-compose up -d

docker-monitoring: ## Start with monitoring stack
	docker-compose --profile monitoring up -d

docker-test: ## Run tests in containers
	docker-compose exec app cargo test
	# Note: frontend tests would need node installed in the app container or run separately

# Kubernetes commands
k8s-deploy: ## Deploy to Kubernetes
	./scripts/deploy-k8s.sh deploy

k8s-delete: ## Delete from Kubernetes
	./scripts/deploy-k8s.sh delete

k8s-status: ## Check Kubernetes deployment status
	./scripts/deploy-k8s.sh status

k8s-logs: ## Show Kubernetes logs
	./scripts/deploy-k8s.sh logs

k8s-port-forward: ## Set up port forwarding
	./scripts/deploy-k8s.sh port-forward

# Helm commands
helm-install: ## Install with Helm
	helm install firefly-reporting ./helm/firefly-reporting

helm-upgrade: ## Upgrade with Helm
	helm upgrade firefly-reporting ./helm/firefly-reporting

helm-uninstall: ## Uninstall with Helm
	helm uninstall firefly-reporting

# Monitoring commands
monitoring-up: ## Start monitoring stack
	docker-compose -f docker-compose.yml -f docker-compose.monitoring.yml up -d

monitoring-down: ## Stop monitoring stack
	docker-compose -f docker-compose.yml -f docker-compose.monitoring.yml down

monitoring-logs: ## Show monitoring logs
	docker-compose -f docker-compose.monitoring.yml logs -f

grafana-open: ## Open Grafana dashboard
	@echo "Opening Grafana at http://localhost:3001"
	@echo "Username: admin, Password: admin"

prometheus-open: ## Open Prometheus
	@echo "Opening Prometheus at http://localhost:9090"
