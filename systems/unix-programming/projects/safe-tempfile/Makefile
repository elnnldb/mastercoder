CC      ?= cc
CFLAGS  ?= -std=c11 -Wall -Wextra -Wpedantic -O0 -g

.PHONY: test clean

test: safe_tempfile
	./safe_tempfile

safe_tempfile: safe_tempfile.c
	$(CC) $(CFLAGS) -o $@ $<

clean:
	rm -f safe_tempfile
