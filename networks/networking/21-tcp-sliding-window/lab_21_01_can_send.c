/*
 * Lab 21-01 — can send
 *
 * WHY: Bytes in flight limited by window.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdint.h>
static int can_send(uint32_t una, uint32_t nxt, uint32_t wnd, uint32_t len) {
    uint32_t in_flight = nxt - una;
    return in_flight + len <= wnd;
}
int main(void) {
    assert(can_send(100, 100, 50, 50));
    assert(!can_send(100, 140, 50, 20));
    puts("21-01 OK");
    return 0;
}

