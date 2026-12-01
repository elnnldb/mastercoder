/*
 * Lab 06-02 — wouldblock is retry
 *
 * WHY: Treat EAGAIN as retryable, not fatal.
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



static int retryable(int err) {
    return err == EAGAIN || err == EWOULDBLOCK || err == EINTR;
}
int main(void) {
    assert(retryable(EAGAIN));
    assert(!retryable(ECONNRESET));
    puts("06-02 OK");
    return 0;
}

