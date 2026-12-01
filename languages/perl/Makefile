ROOT := $(abspath .)

.PHONY: test lab list clean help progress

help:
	@echo "make test           — prove all labs"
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
