ROOT := $(abspath .)
# Prefer Homebrew Bash 4+ on macOS (system /bin/bash is 3.2).
export PATH := /opt/homebrew/bin:/usr/local/bin:$(PATH)

.PHONY: test lab list clean help progress

help:
	@echo "make test           — run all labs"
	@echo "make lab ID=00-01   — run one lab"
	@echo "make list           — list lab IDs"
	@echo "make clean          — remove temp artifacts"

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
	rm -rf .lab_tmp

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
