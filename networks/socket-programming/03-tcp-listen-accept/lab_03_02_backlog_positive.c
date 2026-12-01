/*
 * Lab 03-02 — backlog positive
 *
 * WHY: listen backlog must be positive in our policy.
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



static int backlog_ok(int n) { return n > 0 && n <= 1024; }
int main(void) {
    assert(backlog_ok(16));
    assert(!backlog_ok(0));
    assert(!backlog_ok(4096));
    puts("03-02 OK");
    return 0;
}

