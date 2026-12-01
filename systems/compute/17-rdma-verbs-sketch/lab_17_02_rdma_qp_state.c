/*
 * Lab 17-02 — QP state transitions
 * WHY: Wrong order (RTS before RTR) is invalid.
 * WORKED EXAMPLE: IDLE→RTR→RTS ok; IDLE→RTS deny.
 * HARD MODE: Wipe; add error state.
 */
#include <assert.h>
#include <stdio.h>

enum { IDLE=0, RTR=1, RTS=2 };

static int can_transition(int from, int to) {
    if (from == IDLE && to == RTR) return 1;
    if (from == RTR && to == RTS) return 1;
    return 0;
}

int main(void) {
    assert(can_transition(IDLE, RTR));
    assert(can_transition(RTR, RTS));
    assert(!can_transition(IDLE, RTS));
    puts("17-02 OK");
    return 0;
}
