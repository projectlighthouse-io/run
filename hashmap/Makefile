CC      ?= cc
CFLAGS  ?= -O2 -std=c11 -Wall -Wextra -Wpedantic

bench: bench.c hashmap.c hashmap.h
	$(CC) $(CFLAGS) -o bench bench.c hashmap.c

run: bench
	./bench

clean:
	rm -f bench

.PHONY: run clean
