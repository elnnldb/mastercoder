/*
 * Lab 17-01 — TLS pin set validate (SPKI sha256 allowlist)
 *
 * WHY: Pinning is an allowlist of SPKI digests — unknown pins must fail closed.
 *
 * WORKED EXAMPLE: peer SPKI in set → ok; unknown → reject.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 *
 * FIDELITY: Host façade — synthetic hex digests; not a real TLS stack.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

#define MAX_PINS 8
#define PIN_HEX_LEN 64 /* sha256 hex */

typedef struct {
    char pins[MAX_PINS][PIN_HEX_LEN + 1];
    int count;
} pin_set_t;

int pin_set_add(pin_set_t *s, const char *hex) {
    if (!s || !hex || strlen(hex) != PIN_HEX_LEN) return -1;
    if (s->count >= MAX_PINS) return -1;
    memcpy(s->pins[s->count], hex, PIN_HEX_LEN + 1);
    s->count++;
    return 0;
}

/* 0 = accept, -1 = reject */
int pin_set_validate(const pin_set_t *s, const char *peer_spki_hex) {
    int i;
    if (!s || !peer_spki_hex || strlen(peer_spki_hex) != PIN_HEX_LEN) return -1;
    for (i = 0; i < s->count; i++) {
        if (strcmp(s->pins[i], peer_spki_hex) == 0) return 0;
    }
    return -1;
}

int main(void) {
    static const char *OLD =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    static const char *NEW =
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    static const char *UNK =
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    pin_set_t s;
    memset(&s, 0, sizeof s);
    assert(pin_set_add(&s, OLD) == 0);
    assert(pin_set_add(&s, NEW) == 0);
    assert(pin_set_validate(&s, OLD) == 0);
    assert(pin_set_validate(&s, NEW) == 0);
    assert(pin_set_validate(&s, UNK) == -1);
    assert(pin_set_validate(&s, "short") == -1);
    puts("17-01 OK");
    return 0;
}
