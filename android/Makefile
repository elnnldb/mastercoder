ROOT := $(abspath .)
BUILD := $(ROOT)/build
LIB := $(ROOT)/lib
COROUTINES_VER := 1.9.0
COROUTINES_JAR := $(LIB)/kotlinx-coroutines-core-jvm-$(COROUTINES_VER).jar

.PHONY: harness deps lab test clean

deps:
	@mkdir -p $(LIB)
	@if [ ! -f "$(COROUTINES_JAR)" ]; then \
	  echo "Fetching kotlinx-coroutines-core $(COROUTINES_VER)"; \
	  curl -fsSL -o "$(COROUTINES_JAR)" \
	    "https://repo1.maven.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-core-jvm/$(COROUTINES_VER)/kotlinx-coroutines-core-jvm-$(COROUTINES_VER).jar"; \
	fi

harness: deps
	@mkdir -p $(BUILD)
	kotlinc -cp $(COROUTINES_JAR) -d $(BUILD) $(ROOT)/common/mastercoder/Assert.kt

lab: harness
	@./scripts/run-lab.sh $(LAB)

test: deps
	@./scripts/run-all.sh

clean:
	rm -rf $(BUILD)
