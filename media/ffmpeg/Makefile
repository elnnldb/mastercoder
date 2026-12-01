# Hardcore curriculum — portable C11
CC      ?= cc
CFLAGS  ?= -std=c11 -Wall -Wextra -Wpedantic -O0 -g
BIN_DIR := .lab_bin

.PHONY: lab test clean list help progress

help:
	@echo "make lab ID=00-01   — compile and run one lab"
	@echo "make test           — run all labs"
	@echo "make list           — list lab IDs"
	@echo "make clean          — remove build artifacts"
	@echo "make progress       — TRACK reminder"

list:
	@./scripts/run-lab.sh --list

lab:
ifndef ID
	$(error Usage: make lab ID=00-01)
endif
	@./scripts/run-lab.sh $(ID)

test:
	@./scripts/run-lab.sh --all

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."

clean:
	rm -rf $(BIN_DIR)
