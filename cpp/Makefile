# MasterCoder C++ — primary harness (no CMake required).
# Usage:
#   make test
#   make lab LAB=00-01
#   make progress

CXX      ?= c++
CXXSTD   ?= -std=c++20
CXXFLAGS ?= -Wall -Wextra -Wpedantic -O0 -g
INCLUDES := -Iinclude
BUILD    := build
MANIFEST := labs.manifest

.PHONY: all test lab clean progress check dirs

all: test

dirs:
	@mkdir -p $(BUILD)

# Build + run every lab in labs.manifest
test: dirs
	@fail=0; total=0; \
	while read -r id mod file; do \
	  [ -z "$$id" ] && continue; \
	  total=$$((total+1)); \
	  out="$(BUILD)/$$id"; \
	  echo "==> $$id ($$mod/$$file)"; \
	  if ! $(CXX) $(CXXSTD) $(CXXFLAGS) $(INCLUDES) -pthread -o "$$out" "$$mod/$$file"; then \
	    echo "COMPILE FAIL $$id"; fail=$$((fail+1)); continue; \
	  fi; \
	  if ! "$$out"; then \
	    echo "TEST FAIL $$id"; fail=$$((fail+1)); \
	  fi; \
	done < $(MANIFEST); \
	echo ""; \
	if [ $$fail -eq 0 ]; then echo "ALL $$total LABS PASSED"; else echo "$$fail/$$total LABS FAILED"; exit 1; fi

lab: dirs
	@test -n "$(LAB)" || (echo "usage: make lab LAB=00-01"; exit 1)
	@./scripts/run-lab.sh $(LAB)

check: test

progress:
	@./scripts/progress.sh

clean:
	rm -rf $(BUILD)
