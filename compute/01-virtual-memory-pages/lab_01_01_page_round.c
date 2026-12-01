/*
 * Lab 01-01 — Page round
 *
 * WHY: Addresses map through pages. Round size up to page multiples.
 *
 * WORKED EXAMPLE: page_round(4100, 4096) == 8192.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t page_round_up(uint64_t bytes, uint64_t page) {
    if (page == 0) return 0;
    return (bytes + page - 1) / page * page;
}

uint64_t page_index(uint64_t addr, uint64_t page) {
    return addr / page;
}

int main(void) {
    assert(page_round_up(1, 4096) == 4096);
    assert(page_round_up(4096, 4096) == 4096);
    assert(page_round_up(4100, 4096) == 8192);
    assert(page_index(8192, 4096) == 2);
    puts("01-01 OK");
    return 0;
}

