/*
 * Lab 12-02 — how to close
 *
 * WHY: Policy order: shutdown then close.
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



static int order_ok(const char *a, const char *b) {
    return strcmp(a, "shutdown")==0 && strcmp(b, "close")==0;
}
int main(void) {
    assert(order_ok("shutdown", "close"));
    assert(!order_ok("close", "shutdown"));
    puts("12-02 OK");
    return 0;
}

