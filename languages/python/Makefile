.PHONY: test lab progress

test:
	pytest -q

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:

progress:
	@echo "See progress/TRACK.md — mark [x] only when you can teach the lab."
