/*
 * Lab 00-02 — Connection state machine sketch
 *
 * WHY: Protocols are FSMs — illegal transitions must be rejected.
 *
 * WORKED EXAMPLE: INIT → OPEN → CLOSING → CLOSED; OPEN→OPEN illegal.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef enum { ST_INIT, ST_OPEN, ST_CLOSING, ST_CLOSED } state_t;
typedef enum { EV_CONNECT, EV_CLOSE, EV_FIN } event_t;

static int transition(state_t *s, event_t ev) {
    switch (*s) {
    case ST_INIT:
        if (ev == EV_CONNECT) { *s = ST_OPEN; return 0; }
        return -1;
    case ST_OPEN:
        if (ev == EV_CLOSE) { *s = ST_CLOSING; return 0; }
        return -1;
    case ST_CLOSING:
        if (ev == EV_FIN) { *s = ST_CLOSED; return 0; }
        return -1;
    case ST_CLOSED:
        return -1;
    }
    return -1;
}

int main(void) {
    state_t s = ST_INIT;
    assert(transition(&s, EV_CONNECT) == 0 && s == ST_OPEN);
    assert(transition(&s, EV_CONNECT) < 0); /* illegal */
    assert(transition(&s, EV_CLOSE) == 0 && s == ST_CLOSING);
    assert(transition(&s, EV_FIN) == 0 && s == ST_CLOSED);
    assert(transition(&s, EV_CONNECT) < 0);
    puts("00-02 OK");
    return 0;
}
