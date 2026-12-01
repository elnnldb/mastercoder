/*
 * Lab 15-02 — MAC↔IP binding check (defensive)
 *
 * WHY: Detect conflicting ARP claims for the same IP (local table).
 *
 * WORKED EXAMPLE: Flag when IP maps to a different MAC.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { uint32_t ip; uint8_t mac[6]; int used; } bind_t;

int bind_check(bind_t *t, int n, uint32_t ip, const uint8_t mac[6]) {
    for (int i = 0; i < n; i++) {
        if (t[i].used && t[i].ip == ip) {
            if (memcmp(t[i].mac, mac, 6) != 0) return -1; /* conflict */
            return 0;
        }
    }
    for (int i = 0; i < n; i++) {
        if (!t[i].used) {
            t[i].used = 1;
            t[i].ip = ip;
            memcpy(t[i].mac, mac, 6);
            return 1; /* inserted */
        }
    }
    return -2;
}

int main(void) {
    bind_t t[4] = {{0}};
    uint8_t m1[6] = {2,0,0,0,0,1};
    uint8_t m2[6] = {2,0,0,0,0,2};
    assert(bind_check(t, 4, 0x0A000001u, m1) == 1);
    assert(bind_check(t, 4, 0x0A000001u, m1) == 0);
    assert(bind_check(t, 4, 0x0A000001u, m2) == -1);
    puts("15-02 OK");
    return 0;
}
