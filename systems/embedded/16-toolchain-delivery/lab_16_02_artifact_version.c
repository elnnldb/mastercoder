/*
 * Lab 16-02 — Artifact checksums + versioning
 *
 * WHY: Factories flash the wrong binary without version + checksum gates.
 *
 * WORKED EXAMPLE: embed semver + image CRC; verify blob header.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    char magic[4]; /* "MCFW" */
    uint16_t ver_major;
    uint16_t ver_minor;
    uint32_t payload_crc;
    uint32_t payload_len;
} img_hdr_t;

uint32_t sum_crc(const uint8_t *p, size_t n) {
    uint32_t s = 0;
    for (size_t i = 0; i < n; i++) {
        s += p[i];
    }
    return s;
}

int verify_artifact(const img_hdr_t *h, const uint8_t *payload) {
    if (memcmp(h->magic, "MCFW", 4) != 0) {
        return 0;
    }
    if (h->payload_crc != sum_crc(payload, h->payload_len)) {
        return 0;
    }
    return 1;
}

int main(void) {
    sim_reset_all();
    uint8_t payload[] = {10, 20, 30, 40};
    img_hdr_t h;
    memcpy(h.magic, "MCFW", 4);
    h.ver_major = 1;
    h.ver_minor = 4;
    h.payload_len = sizeof(payload);
    h.payload_crc = sum_crc(payload, sizeof(payload));
    assert(verify_artifact(&h, payload));
    payload[0]++;
    assert(!verify_artifact(&h, payload));
    puts("16-02 OK");
    return 0;
}
