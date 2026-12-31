install:
	#helm install loki grafana-community/loki --namespace karthick --values values.yaml
	helm upgrade --install loki grafana-community/loki --version 19.4.0 -n karthick -f values.yaml

upgrade:
	helm upgrade loki grafana-community/loki --namespace karthick --values values.yaml

delete-writer-job:
	kubectl delete job writer -n karthick

apply-writer-job:
	kubectl apply -f writer.yaml -n karthick

delete-reader-job:
	kubectl delete job reader -n karthick

apply-reader-job:
	kubectl apply -f reader.yaml -n karthick

delete-all-jobs:
	$(MAKE) delete-writer-job && $(MAKE) delete-reader-job

apply-write-read-job:
	$(MAKE) apply-writer-job && $(MAKE) apply-reader-job

uninstall:
	helm uninstall loki -n karthick || true
	kubectl delete pod loki-ingester-0 -n karthick --force || true
	kubectl delete pod loki-ingester-1 -n karthick --force || true
	kubectl delete pod loki-ingester-2 -n karthick --force || true
	kubectl delete pod loki-ingester-3 -n karthick --force || true
	kubectl delete pod loki-ingester-4 -n karthick --force || true
	kubectl delete pod loki-ingester-5 -n karthick --force || true
	kubectl delete pvc --all -n karthick || true

now:
	kubectl delete jobs --all -n karthick
	kubectl create -f ../../build/job.yaml -n karthick

now-delete:
	kubectl delete jobs --all -n karthick

# Uses the root Makefile, which sets IMAGE and TAG and builds from the project root
.PHONY: build
build:
	$(MAKE) -C ../.. build

logs:
	kubectl logs job/loki-load-test -n karthick -f