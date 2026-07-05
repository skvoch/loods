.PHONY: up down recreate status

CLUSTER_NAME := loods
MANIFEST := test/k8s/workloads.yaml

up:
	-kind create cluster --name $(CLUSTER_NAME)
	kubectl apply -f $(MANIFEST)
	kubectl wait --for=condition=Available deployment/nginx -n test-one --timeout=120s
	kubectl wait --for=condition=Available deployment/nginx -n test-two --timeout=120s

down:
	-kind delete cluster --name $(CLUSTER_NAME)

recreate: down up

status:
	kubectl get nodes
	kubectl get pods -A