/*
 * Lab 11-02 — unix path cap
 *
 * WHY: sun_path must be non-empty and fit.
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



static int path_ok(const char *p) {
    if (!p || !*p) return 0;
    return strlen(p) < sizeof(((struct sockaddr_un*)0)->sun_path);
}
int main(void) {
    assert(path_ok("/tmp/a.sock"));
    assert(!path_ok(""));
    puts("11-02 OK");
    return 0;
}

