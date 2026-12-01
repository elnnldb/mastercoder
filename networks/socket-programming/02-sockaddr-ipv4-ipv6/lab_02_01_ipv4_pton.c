/*
 * Lab 02-01 — ipv4 pton
 *
 * WHY: Parse 127.0.0.1 into network order.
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



int main(void) {
    struct in_addr a;
    assert(inet_pton(AF_INET, "127.0.0.1", &a) == 1);
    assert(a.s_addr == htonl(INADDR_LOOPBACK));
    assert(inet_pton(AF_INET, "not-an-ip", &a) == 0);
    puts("02-01 OK");
    return 0;
}

