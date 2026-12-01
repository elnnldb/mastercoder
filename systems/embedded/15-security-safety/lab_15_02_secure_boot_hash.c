/*
 * Lab 15-02 — Secure boot hash check sketch
 *
 * WHY: Booting unsigned/unhashed images invites implants.
 * NEVER store private keys as string literals in firmware (comments included).
 *
 * WORKED EXAMPLE: compute image digest; compare to expected; reject mismatch.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

uint32_t tiny_hash(const uint8_t *p, size_t n) {
    uint32_t h = 2166136261u;
    for (size_t i = 0; i < n; i++) {
        h ^= p[i];
        h *= 16777619u;
    }
    return h;
}

int verify_image(const uint8_t *img, size_t n, uint32_t expected) {
    return tiny_hash(img, n) == expected;
}

int main(void) {
    sim_reset_all();
    uint8_t img[] = {0x00, 0x01, 0x02, 0xDE, 0xAD};
    uint32_t good = tiny_hash(img, sizeof(img));
    assert(verify_image(img, sizeof(img), good));
    img[0] ^= 1;
    assert(!verify_image(img, sizeof(img), good));
    /* Policy reminder: provisioning keys live in HSM/OTP — not in this source tree. */
    puts("15-02 OK");
    return 0;
}
