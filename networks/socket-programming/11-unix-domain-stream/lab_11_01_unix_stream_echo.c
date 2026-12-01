/*
 * Lab 11-01 — unix stream echo
 *
 * WHY: AF_UNIX stream echo on a temp path.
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
    char path[] = "/tmp/mc_sock_XXXXXX";
    int tfd = mkstemp(path);
    assert(tfd >= 0);
    close(tfd);
    unlink(path); /* mkstemp created a file; we want the name only */

    int srv = socket(AF_UNIX, SOCK_STREAM, 0);
    assert(srv >= 0);
    struct sockaddr_un addr;
    memset(&addr, 0, sizeof addr);
    addr.sun_family = AF_UNIX;
    strncpy(addr.sun_path, path, sizeof addr.sun_path - 1);
    assert(bind(srv, (struct sockaddr *)&addr, sizeof addr) == 0);
    assert(listen(srv, 1) == 0);

    int cli = socket(AF_UNIX, SOCK_STREAM, 0);
    assert(cli >= 0);
    assert(connect(cli, (struct sockaddr *)&addr, sizeof addr) == 0);
    int s = accept(srv, NULL, NULL);
    assert(s >= 0);
    assert(send(cli, "u", 1, 0) == 1);
    char b;
    assert(recv(s, &b, 1, 0) == 1);
    assert(b == 'u');
    close(cli); close(s); close(srv);
    unlink(path);
    puts("11-01 OK");
    return 0;
}

