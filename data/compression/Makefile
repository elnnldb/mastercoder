.PHONY: lab test check clippy progress

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:

test:
	cargo test --workspace --lib

check:
	cargo test --workspace --lib --no-run
	cargo test --workspace --lib

clippy:
	cargo clippy --workspace --all-targets -- -W warnings

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
