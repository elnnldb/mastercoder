/*
 * Lab 04-01 — Pairing state machine (concepts)
 *
 * WHY: Pairing is a state machine — not a single HCI call.
 *
 * WORKED EXAMPLE: legacy pairing phases: idle→feature→confirm→random→done.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

typedef enum {
    PAIR_IDLE = 0,
    PAIR_FEATURE_EXCHANGE,
    PAIR_CONFIRM,
    PAIR_RANDOM,
    PAIR_BONDED,
    PAIR_FAILED
} pair_state_t;

typedef enum {
    EV_START, EV_FEATURES_OK, EV_CONFIRM_OK, EV_RANDOM_OK, EV_ABORT
} pair_event_t;

pair_state_t pair_step(pair_state_t s, pair_event_t e) {
    if (e == EV_ABORT) return PAIR_FAILED;
    switch (s) {
    case PAIR_IDLE:
        return e == EV_START ? PAIR_FEATURE_EXCHANGE : s;
    case PAIR_FEATURE_EXCHANGE:
        return e == EV_FEATURES_OK ? PAIR_CONFIRM : s;
    case PAIR_CONFIRM:
        return e == EV_CONFIRM_OK ? PAIR_RANDOM : s;
    case PAIR_RANDOM:
        return e == EV_RANDOM_OK ? PAIR_BONDED : s;
    default:
        return s;
    }
}

int main(void) {
    sim_reset_all();
    pair_state_t s = PAIR_IDLE;
    s = pair_step(s, EV_START);
    s = pair_step(s, EV_FEATURES_OK);
    s = pair_step(s, EV_CONFIRM_OK);
    s = pair_step(s, EV_RANDOM_OK);
    assert(s == PAIR_BONDED);
    s = pair_step(PAIR_CONFIRM, EV_ABORT);
    assert(s == PAIR_FAILED);
    puts("04-01 OK");
    return 0;
}
