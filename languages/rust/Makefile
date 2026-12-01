.PHONY: lab test check clippy progress

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:

test:
	cargo test --workspace

check:
	cargo test --workspace --no-run
	cargo test --workspace

# Advisory until labs are implemented (stubs trip unused-import lints).
clippy:
	cargo clippy --workspace --all-targets -- -W warnings || true

progress:
	@./scripts/progress.sh
