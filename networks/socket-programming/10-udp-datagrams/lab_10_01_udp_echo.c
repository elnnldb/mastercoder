/*
 * Lab 10-01 — udp echo
 *
 * WHY: Loopback UDP sendto/recvfrom roundtrip.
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
    int srv = socket(AF_INET, SOCK_DGRAM, 0);
    assert(srv >= 0);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons(0);
    assert(bind(srv, (struct sockaddr *)&addr, sizeof addr) == 0);
    socklen_t len = sizeof addr;
    assert(getsockname(srv, (struct sockaddr *)&addr, &len) == 0);

    int cli = socket(AF_INET, SOCK_DGRAM, 0);
    assert(cli >= 0);
    const char *msg = "udp";
    assert(sendto(cli, msg, 3, 0, (struct sockaddr *)&addr, sizeof addr) == 3);
    char buf[8];
    struct sockaddr_in peer;
    socklen_t plen = sizeof peer;
    ssize_t r = recvfrom(srv, buf, sizeof buf, 0, (struct sockaddr *)&peer, &plen);
    assert(r == 3);
    assert(memcmp(buf, "udp", 3) == 0);
    close(cli); close(srv);
    puts("10-01 OK");
    return 0;
}

