#!/bin/bash

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
NAMESPACE="firefly-reporting"
CONTEXT=${KUBECTL_CONTEXT:-$(kubectl config current-context)}

echo -e "${GREEN}Deploying Firefly Reporting to Kubernetes${NC}"
echo -e "Context: ${YELLOW}$CONTEXT${NC}"
echo -e "Namespace: ${YELLOW}$NAMESPACE${NC}"

# Check if kubectl is available
if ! command -v kubectl &> /dev/null; then
    echo -e "${RED}kubectl is not installed or not in PATH${NC}"
    exit 1
fi

# Check if kustomize is available
if ! command -v kustomize &> /dev/null; then
    echo -e "${YELLOW}kustomize not found, using kubectl apply -k${NC}"
    KUSTOMIZE_CMD="kubectl apply -k"
else
    KUSTOMIZE_CMD="kustomize build | kubectl apply -f -"
fi

# Function to wait for deployment
wait_for_deployment() {
    local deployment=$1
    echo -e "${YELLOW}Waiting for deployment $deployment to be ready...${NC}"
    kubectl wait --for=condition=available --timeout=300s deployment/$deployment -n $NAMESPACE
}

# Function to check if namespace exists
check_namespace() {
    if kubectl get namespace $NAMESPACE &> /dev/null; then
        echo -e "${GREEN}Namespace $NAMESPACE already exists${NC}"
    else
        echo -e "${YELLOW}Creating namespace $NAMESPACE${NC}"
        kubectl create namespace $NAMESPACE
    fi
}

# Main deployment function
deploy() {
    echo -e "${GREEN}Starting deployment...${NC}"
    
    # Apply all resources
    cd k8s
    if command -v kustomize &> /dev/null; then
        kustomize build . | kubectl apply -f -
    else
        kubectl apply -k .
    fi
    cd ..
    
    echo -e "${GREEN}Resources applied successfully${NC}"
    
    # Wait for deployments to be ready
    echo -e "${YELLOW}Waiting for deployments to be ready...${NC}"
    wait_for_deployment "redis"
    wait_for_deployment "backend"
    wait_for_deployment "frontend"
    
    echo -e "${GREEN}All deployments are ready!${NC}"
    
    # Show status
    kubectl get pods -n $NAMESPACE
    kubectl get services -n $NAMESPACE
    kubectl get ingress -n $NAMESPACE
}

# Function to delete all resources
delete() {
    echo -e "${RED}Deleting all resources...${NC}"
    cd k8s
    if command -v kustomize &> /dev/null; then
        kustomize build . | kubectl delete -f -
    else
        kubectl delete -k .
    fi
    cd ..
    echo -e "${GREEN}Resources deleted successfully${NC}"
}

# Function to show status
status() {
    echo -e "${GREEN}Checking status...${NC}"
    kubectl get all -n $NAMESPACE
    echo -e "\n${GREEN}Ingress:${NC}"
    kubectl get ingress -n $NAMESPACE
    echo -e "\n${GREEN}HPA:${NC}"
    kubectl get hpa -n $NAMESPACE
}

# Function to show logs
logs() {
    local component=${1:-backend}
    echo -e "${GREEN}Showing logs for $component...${NC}"
    kubectl logs -f -l app.kubernetes.io/component=$component -n $NAMESPACE
}

# Function to port-forward for local access
port_forward() {
    echo -e "${GREEN}Setting up port forwarding...${NC}"
    echo -e "${YELLOW}Frontend will be available at http://localhost:3000${NC}"
    echo -e "${YELLOW}Backend will be available at http://localhost:8080${NC}"
    echo -e "${YELLOW}Press Ctrl+C to stop${NC}"
    
    kubectl port-forward service/frontend-service 3000:80 -n $NAMESPACE &
    kubectl port-forward service/backend-service 8080:8080 -n $NAMESPACE &
    
    wait
}

# Parse command line arguments
case "${1:-deploy}" in
    deploy)
        deploy
        ;;
    delete)
        delete
        ;;
    status)
        status
        ;;
    logs)
        logs $2
        ;;
    port-forward)
        port_forward
        ;;
    *)
        echo "Usage: $0 {deploy|delete|status|logs [component]|port-forward}"
        echo "  deploy       - Deploy all resources"
        echo "  delete       - Delete all resources"
        echo "  status       - Show deployment status"
        echo "  logs         - Show logs (optional component: backend|frontend|redis)"
        echo "  port-forward - Set up port forwarding for local access"
        exit 1
        ;;
esac