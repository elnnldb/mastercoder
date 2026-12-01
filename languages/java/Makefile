ROOT := $(abspath .)
BUILD := $(ROOT)/build
COMMON := $(ROOT)/common

.PHONY: harness lab clean list

harness:
	@mkdir -p $(BUILD)
	javac -d $(BUILD) $(COMMON)/mastercoder/Assert.java

# usage: make lab LAB=00-01
lab: harness
	@./scripts/run-lab.sh $(LAB)

list:
	@find . -name 'Lab*.java' | sort

clean:
	rm -rf $(BUILD)
