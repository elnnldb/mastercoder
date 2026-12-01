.PHONY: venv test lab progress

venv:
	python3 -m venv .venv
	.venv/bin/pip -q install -U pip pytest pytest-asyncio

test:
	@if [ -x .venv/bin/pytest ]; then .venv/bin/pytest -q; else pytest -q; fi

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
