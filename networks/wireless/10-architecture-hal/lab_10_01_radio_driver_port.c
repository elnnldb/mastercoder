/*
 * Lab 10-01 — Radio driver port (vtable)
 *
 * WHY: HAL ports isolate chip SDKs behind a thin radio ops table.
 *
 * WORKED EXAMPLE: fake radio TX via function pointers.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    int (*tx)(const uint8_t *p, size_t n);
    int (*rx_ready)(void);
} radio_ops_t;

static uint8_t last[32];
static size_t last_n;
static int fake_tx(const uint8_t *p, size_t n) {
    if (n > sizeof last) n = sizeof last;
    memcpy(last, p, n); last_n = n; return (int)n;
}
static int fake_rx_ready(void) { return 0; }

int radio_send(const radio_ops_t *ops, const uint8_t *p, size_t n) {
    if (!ops || !ops->tx) return -1;
    return ops->tx(p, n);
}

int main(void) {
    sim_reset_all();
    radio_ops_t ops = {fake_tx, fake_rx_ready};
    uint8_t pkt[] = {0x01, 0x02, 0x03};
    assert(radio_send(&ops, pkt, 3) == 3);
    assert(last_n == 3 && last[2] == 0x03);
    puts("10-01 OK");
    return 0;
}
