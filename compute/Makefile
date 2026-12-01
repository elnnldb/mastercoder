# Hardcore curriculum — C11 + Python GPU sims
CC      ?= cc
CFLAGS  ?= -std=c11 -Wall -Wextra -Wpedantic -O0 -g
BIN_DIR := .lab_bin
PYTHON  ?= $(shell if [ -x .venv/bin/python ]; then echo .venv/bin/python; else echo python3; fi)

.PHONY: venv lab test clean list help progress

help:
	@echo "make venv            — create .venv + pytest (GPU labs)"
	@echo "make lab ID=00-01    — run one lab (C or Python)"
	@echo "make test            — run all labs"
	@echo "make list            — list lab IDs"
	@echo "make clean           — remove build artifacts"

venv:
	python3 -m venv .venv
	.venv/bin/pip install -q pytest

list:
	@./scripts/run-lab.sh --list

lab:
ifndef ID
	$(error Usage: make lab ID=00-01)
endif
	@./scripts/run-lab.sh $(ID)

test:
	@./scripts/run-lab.sh --all

clean:
	rm -rf $(BIN_DIR)

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
