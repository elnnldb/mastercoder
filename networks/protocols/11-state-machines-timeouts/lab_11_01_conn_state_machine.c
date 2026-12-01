/*
 * Lab 11-01 — Protocol connection FSM
 *
 * WHY: Handshake → Established → Teardown; events drive transitions.
 *
 * WORKED EXAMPLE: HELLO→OK establishes; ERROR from Established closes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef enum { C_IDLE, C_HANDSHAKE, C_ESTABLISHED, C_CLOSED } cstate_t;
typedef enum { E_HELLO, E_OK, E_ERR, E_BYE } cevent_t;

static int step(cstate_t *s, cevent_t e) {
    switch (*s) {
    case C_IDLE:
        if (e == E_HELLO) { *s = C_HANDSHAKE; return 0; }
        return -1;
    case C_HANDSHAKE:
        if (e == E_OK) { *s = C_ESTABLISHED; return 0; }
        if (e == E_ERR) { *s = C_CLOSED; return 0; }
        return -1;
    case C_ESTABLISHED:
        if (e == E_BYE || e == E_ERR) { *s = C_CLOSED; return 0; }
        return -1;
    case C_CLOSED:
        return -1;
    }
    return -1;
}

int main(void) {
    cstate_t s = C_IDLE;
    assert(step(&s, E_HELLO) == 0 && s == C_HANDSHAKE);
    assert(step(&s, E_OK) == 0 && s == C_ESTABLISHED);
    assert(step(&s, E_BYE) == 0 && s == C_CLOSED);
    puts("11-01 OK");
    return 0;
}
