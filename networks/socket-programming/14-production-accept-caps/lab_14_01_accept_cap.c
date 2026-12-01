/*
 * Lab 14-01 — accept cap
 *
 * WHY: Stop accepting after cap.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <arpa/inet.h>
#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <netdb.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <sys/un.h>
#include <unistd.h>
#include <stdint.h>



static int accept_budget(int accepted, int cap) { return accepted < cap; }
int main(void) {
    assert(accept_budget(3, 4));
    assert(!accept_budget(4, 4));
    puts("14-01 OK");
    return 0;
}

