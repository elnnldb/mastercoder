/*
 * Lab 19-01 — TCP echo with read timeout
 *
 * WHY: Slowloris-style clients hold workers forever without SO_RCVTIMEO / select.
 * Bound every read so the process can reclaim the fd and stay responsive.
 *
 * WORKED EXAMPLE: echo "ping" over loopback; a silent peer hits timeout (EAGAIN/EWOULDBLOCK).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

static int listen_loopback(uint16_t *out_port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    assert(fd >= 0);
    int yes = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &yes, sizeof yes);

    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons(0); /* ephemeral */
    assert(bind(fd, (struct sockaddr *)&addr, sizeof addr) == 0);
    assert(listen(fd, 8) == 0);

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

static void set_recv_timeout_ms(int fd, int ms) {
    struct timeval tv;
    tv.tv_sec = ms / 1000;
    tv.tv_usec = (ms % 1000) * 1000;
    assert(setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv) == 0);
}

/* Read up to n bytes; returns bytes, 0 on peer close, -1 on timeout/error. */
static ssize_t echo_once(int client, char *buf, size_t n) {
    ssize_t r = recv(client, buf, n, 0);
    if (r > 0) {
        ssize_t w = send(client, buf, (size_t)r, 0);
        assert(w == r);
    }
    return r;
}

int main(void) {
    uint16_t port = 0;
    int srv = listen_loopback(&port);

    /* Happy path: client sends, server echoes. */
    int c1 = connect_loopback(port);
    int s1 = accept(srv, NULL, NULL);
    assert(s1 >= 0);
    set_recv_timeout_ms(s1, 200);

    const char *msg = "ping";
    assert(send(c1, msg, 4, 0) == 4);
    char buf[64];
    assert(echo_once(s1, buf, sizeof buf) == 4);
    assert(memcmp(buf, "ping", 4) == 0);

    char reply[64];
    ssize_t got = recv(c1, reply, sizeof reply, 0);
    assert(got == 4);
    assert(memcmp(reply, "ping", 4) == 0);
    close(c1);
    close(s1);

    /* Timeout path: accept a client that never writes. */
    int c2 = connect_loopback(port);
    int s2 = accept(srv, NULL, NULL);
    assert(s2 >= 0);
    set_recv_timeout_ms(s2, 50);
    errno = 0;
    ssize_t r = echo_once(s2, buf, sizeof buf);
    assert(r < 0);
    assert(errno == EAGAIN || errno == EWOULDBLOCK);
    close(c2);
    close(s2);
    close(srv);

    puts("19-01 OK");
    return 0;
}
