/*
 * Lab 20-01 — fin wait
 *
 * WHY: Active closer enters FIN_WAIT_1 on FIN.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
enum { ESTABLISHED, FIN_WAIT_1, CLOSE_WAIT };
#define TH_FIN 0x01
static int on_send_fin(int st) { return st == ESTABLISHED ? FIN_WAIT_1 : -1; }
static int on_recv_fin(int st) { return st == ESTABLISHED ? CLOSE_WAIT : -1; }
int main(void) {
    assert(on_send_fin(ESTABLISHED) == FIN_WAIT_1);
    assert(on_recv_fin(ESTABLISHED) == CLOSE_WAIT);
    puts("20-01 OK");
    return 0;
}

