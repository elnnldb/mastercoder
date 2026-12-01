/*
 * Lab 02-02 — port endian
 *
 * WHY: Ports on the wire are network byte order.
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
    uint16_t host = 8080;
    uint16_t net = htons(host);
    assert(ntohs(net) == 8080);
    puts("02-02 OK");
    return 0;
}

