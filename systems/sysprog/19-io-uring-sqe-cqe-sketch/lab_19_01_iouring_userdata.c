/*
 * Lab 19-01 — SQE user_data correlate
 * WHY: Completions must map back to in-flight requests.
 * WORKED EXAMPLE: submit id=7; cqe user_data=7 matches.
 * HARD MODE: Wipe; track outstanding set.
 */
#include <assert.h>
#include <stdio.h>

typedef struct { unsigned long user_data; int opcode; } sqe_t;
typedef struct { unsigned long user_data; int res; } cqe_t;

static int matches(sqe_t s, cqe_t c) { return s.user_data == c.user_data; }

int main(void) {
    sqe_t s = {7, 1};
    cqe_t c = {7, 64};
    assert(matches(s, c));
    cqe_t bad = {8, 64};
    assert(!matches(s, bad));
    puts("19-01 OK");
    return 0;
}
