.PHONY: test lab

ZIG ?= zig

test:
	@for f in $$(find . -name 'lab_*.zig' | sort); do echo "== $$f"; $(ZIG) test $$f; done

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:
