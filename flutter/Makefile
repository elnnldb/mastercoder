.PHONY: lab test check progress

lab:
	@./scripts/run-lab.sh $(filter-out $@,$(MAKECMDGOALS))

%:
	@:

test:
	@./scripts/run-lab.sh --all

check:
	@./scripts/progress.sh --check-files
	@if command -v flutter >/dev/null 2>&1; then \
	  for d in [0-9][0-9]-*; do \
	    echo "analyze $$d"; \
	    (cd $$d && flutter analyze --no-fatal-infos) || true; \
	  done; \
	elif command -v dart >/dev/null 2>&1; then \
	  for d in [0-9][0-9]-*; do \
	    if ! grep -q "sdk: flutter" $$d/pubspec.yaml; then \
	      (cd $$d && dart analyze) || true; \
	    fi; \
	  done; \
	else \
	  echo "Flutter/Dart SDK not installed — scaffold only. Skipping analyze."; \
	fi

progress:
	@./scripts/progress.sh
