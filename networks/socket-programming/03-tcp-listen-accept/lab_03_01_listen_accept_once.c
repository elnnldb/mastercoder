/*
 * Lab 03-01 — listen accept once
 *
 * WHY: Real loopback accept returns a connected fd.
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


static int listen_loopback(uint16_t *out_port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    assert(fd >= 0);
    int yes = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &yes, sizeof yes);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons(0);
    assert(bind(fd, (struct sockaddr *)&addr, sizeof addr) == 0);
    assert(listen(fd, 16) == 0);
    socklen_t len = sizeof addr;
    assert(getsockname(fd, (struct sockaddr *)&addr, &len) == 0);
    *out_port = ntohs(addr.sin_port);
    return fd;
}

static int connect_loopback(uint16_t port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    assert(fd >= 0);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons(port);
    assert(connect(fd, (struct sockaddr *)&addr, sizeof addr) == 0);
    return fd;
}

static void __attribute__((unused)) set_nonblock(int fd) {
    int fl = fcntl(fd, F_GETFL, 0);
    assert(fl >= 0);
    assert(fcntl(fd, F_SETFL, fl | O_NONBLOCK) == 0);
}


int main(void) {
    uint16_t port=0;
    int srv = listen_loopback(&port);
    int c = connect_loopback(port);
    int s = accept(srv, NULL, NULL);
    assert(s >= 0);
    char buf[8];
    assert(send(c, "hi", 2, 0) == 2);
    assert(recv(s, buf, sizeof buf, 0) == 2);
    assert(memcmp(buf, "hi", 2) == 0);
    close(c); close(s); close(srv);
    puts("03-01 OK");
    return 0;
}

