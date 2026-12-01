.PHONY: lab test check progress
lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))
%:
	@:
test:
	@./scripts/run-lab.sh --all
check:
	@./scripts/run-lab.sh --analyze
progress:
	@./scripts/progress.sh
