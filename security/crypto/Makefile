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

clippy:
	cargo clippy --workspace --all-targets -- -W warnings

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
