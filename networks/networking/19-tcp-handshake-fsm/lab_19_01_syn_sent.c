/*
 * Lab 19-01 — syn sent
 *
 * WHY: Client sends SYN from CLOSED.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
enum { CLOSED, SYN_SENT, SYN_RCVD, ESTABLISHED, LISTEN };
#define TH_SYN 0x02
#define TH_ACK 0x10
static int client_on_send(int st, int flags) {
    if (st == CLOSED && (flags & TH_SYN) && !(flags & TH_ACK)) return SYN_SENT;
    return -1;
}
int main(void) {
    assert(client_on_send(CLOSED, TH_SYN) == SYN_SENT);
    assert(client_on_send(CLOSED, TH_SYN|TH_ACK) == -1);
    puts("19-01 OK");
    return 0;
}

