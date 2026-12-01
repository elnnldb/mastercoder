/*
 * Lab 19-02 — estab
 *
 * WHY: Complete handshake to ESTABLISHED.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
enum { CLOSED, SYN_SENT, SYN_RCVD, ESTABLISHED, LISTEN };
#define TH_SYN 0x02
#define TH_ACK 0x10
static int server_on_syn(int st) { return st == LISTEN ? SYN_RCVD : -1; }
static int server_on_ack(int st) { return st == SYN_RCVD ? ESTABLISHED : -1; }
static int client_on_synack(int st) { return st == SYN_SENT ? ESTABLISHED : -1; }
int main(void) {
    assert(server_on_syn(LISTEN) == SYN_RCVD);
    assert(server_on_ack(SYN_RCVD) == ESTABLISHED);
    assert(client_on_synack(SYN_SENT) == ESTABLISHED);
    assert(server_on_ack(LISTEN) == -1);
    puts("19-02 OK");
    return 0;
}

