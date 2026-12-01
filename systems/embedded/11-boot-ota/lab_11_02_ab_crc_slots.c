/*
 * Lab 11-02 — A/B slot manager + CRC image check
 *
 * WHY: OTA without a fallback slot bricks units; CRC/hash gates boot.
 *
 * WORKED EXAMPLE: two slots; prefer valid higher version; CRC must match.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    uint32_t version;
    uint32_t crc;
    uint8_t image[16];
    int valid_flag;
} slot_t;

static slot_t slots[2];

uint32_t crc32_sum(const uint8_t *p, size_t n) {
    /* Tiny non-crypto checksum for labs — not IEEE CRC32. */
    uint32_t s = 0;
    for (size_t i = 0; i < n; i++) {
        s = (s * 131u) + p[i];
    }
    return s;
}

int slot_seal(int idx) {
    slots[idx].crc = crc32_sum(slots[idx].image, sizeof(slots[idx].image));
    slots[idx].valid_flag = 1;
    return 0;
}

int slot_verify(int idx) {
    if (!slots[idx].valid_flag) {
        return 0;
    }
    return slots[idx].crc == crc32_sum(slots[idx].image, sizeof(slots[idx].image));
}

int select_boot_slot(void) {
    int best = -1;
    uint32_t best_ver = 0;
    for (int i = 0; i < 2; i++) {
        if (slot_verify(i) && slots[i].version >= best_ver) {
            best = i;
            best_ver = slots[i].version;
        }
    }
    return best;
}

int main(void) {
    sim_reset_all();
    memset(slots, 0, sizeof(slots));
    slots[0].version = 1;
    memset(slots[0].image, 0x11, sizeof(slots[0].image));
    slot_seal(0);
    slots[1].version = 2;
    memset(slots[1].image, 0x22, sizeof(slots[1].image));
    slot_seal(1);
    assert(select_boot_slot() == 1);
    slots[1].image[0] ^= 0xFF; /* corrupt */
    assert(!slot_verify(1));
    assert(select_boot_slot() == 0);
    puts("11-02 OK");
    return 0;
}
