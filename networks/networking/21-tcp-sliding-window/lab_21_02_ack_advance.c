/*
 * Lab 21-02 — ack advance
 *
 * WHY: Cumulative ACK advances una.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdint.h>
static uint32_t on_ack(uint32_t una, uint32_t ack) {
    return (ack - una) < 0x80000000u ? (ack > una ? ack : una) : una; /* wrap-safe-ish sketch */
}
int main(void) {
    assert(on_ack(100, 150) == 150);
    assert(on_ack(100, 90) == 100); /* old ack ignored in this sketch */
    puts("21-02 OK");
    return 0;
}

