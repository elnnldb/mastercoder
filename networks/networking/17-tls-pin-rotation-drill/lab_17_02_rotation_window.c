/*
 * Lab 17-02 — Pin rotation window (old+new); reject unknown
 *
 * WHY: Rotation needs an overlap window so clients with either pin still connect.
 *
 * WORKED EXAMPLE: window holds old+new; after revoke, only new remains.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 *
 * FIDELITY: Host façade — synthetic hex digests; not a real TLS stack.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

#define PIN_HEX_LEN 64

typedef struct {
    char old_pin[PIN_HEX_LEN + 1];
    char new_pin[PIN_HEX_LEN + 1];
    int has_old; /* 1 during rotation window */
} pin_window_t;

void pin_window_begin(pin_window_t *w, const char *old_hex, const char *new_hex) {
    memset(w, 0, sizeof *w);
    memcpy(w->old_pin, old_hex, PIN_HEX_LEN + 1);
    memcpy(w->new_pin, new_hex, PIN_HEX_LEN + 1);
    w->has_old = 1;
}

void pin_window_revoke_old(pin_window_t *w) {
    w->has_old = 0;
    w->old_pin[0] = '\0';
}

/* 0 accept, -1 reject */
int pin_window_check(const pin_window_t *w, const char *peer_spki_hex) {
    if (!w || !peer_spki_hex || strlen(peer_spki_hex) != PIN_HEX_LEN) return -1;
    if (strcmp(w->new_pin, peer_spki_hex) == 0) return 0;
    if (w->has_old && strcmp(w->old_pin, peer_spki_hex) == 0) return 0;
    return -1;
}

int main(void) {
    static const char *OLD =
        "1111111111111111111111111111111111111111111111111111111111111111";
    static const char *NEW =
        "2222222222222222222222222222222222222222222222222222222222222222";
    static const char *UNK =
        "3333333333333333333333333333333333333333333333333333333333333333";
    pin_window_t w;
    pin_window_begin(&w, OLD, NEW);
    assert(pin_window_check(&w, OLD) == 0);
    assert(pin_window_check(&w, NEW) == 0);
    assert(pin_window_check(&w, UNK) == -1);
    pin_window_revoke_old(&w);
    assert(pin_window_check(&w, OLD) == -1);
    assert(pin_window_check(&w, NEW) == 0);
    puts("17-02 OK");
    return 0;
}
