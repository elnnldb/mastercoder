/*
 * Lab 04-02 — MQTT CONNECT flags sketch
 *
 * WHY: CONNECT variable header has flags for will/user/pass/clean.
 *
 * WORKED EXAMPLE: clean=1, will=0, user=1, pass=0 → 0x82.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

enum {
    CF_CLEAN = 1u << 1,
    CF_WILL = 1u << 2,
    CF_WILL_QOS_SHIFT = 3,
    CF_WILL_RETAIN = 1u << 5,
    CF_PASSWORD = 1u << 6,
    CF_USERNAME = 1u << 7
};

static uint8_t pack_connect_flags(int clean, int will, int user, int pass) {
    uint8_t f = 0;
    if (clean) f |= (uint8_t)CF_CLEAN;
    if (will) f |= (uint8_t)CF_WILL;
    if (user) f |= (uint8_t)CF_USERNAME;
    if (pass) f |= (uint8_t)CF_PASSWORD;
    return f;
}

static int has_username(uint8_t f) { return (f & CF_USERNAME) != 0; }

int main(void) {
    uint8_t f = pack_connect_flags(1, 0, 1, 0);
    assert(f == (CF_CLEAN | CF_USERNAME));
    assert(has_username(f));
    assert((f & CF_WILL) == 0);
    puts("04-02 OK");
    return 0;
}
