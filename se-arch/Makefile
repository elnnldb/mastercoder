.PHONY: test lab progress venv

PYTHON ?= $(shell if [ -x .venv/bin/python ]; then echo .venv/bin/python; else echo python3; fi)

venv:
	python3 -m venv .venv
	.venv/bin/pip install -q pytest

test:
	$(PYTHON) -m pytest -q

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
