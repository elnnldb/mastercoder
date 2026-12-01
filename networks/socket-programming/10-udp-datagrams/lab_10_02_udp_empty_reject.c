/*
 * Lab 10-02 — udp empty reject
 *
 * WHY: Policy: reject zero-length application payloads.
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



static int payload_ok(ssize_t n) { return n > 0; }
int main(void) {
    assert(payload_ok(1));
    assert(!payload_ok(0));
    puts("10-02 OK");
    return 0;
}

