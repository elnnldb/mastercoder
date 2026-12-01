/*
 * Lab 00-02 — fail closed timeout
 *
 * WHY: Unbounded blocking reads are not production-ready.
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



static int timeout_required(int is_prod) { return is_prod; }
int main(void) {
    assert(timeout_required(1));
    assert(!timeout_required(0)); /* lab may omit briefly */
    puts("00-02 OK");
    return 0;
}

