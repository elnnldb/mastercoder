/*
 * Lab 15-01 — checklist
 *
 * WHY: All gates required.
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



typedef struct { int timeouts; int loops; int shutdown_ok; int accept_caps; } gates_t;
static int release_ok(gates_t g) {
    return g.timeouts && g.loops && g.shutdown_ok && g.accept_caps;
}
int main(void) {
    gates_t good = {1,1,1,1};
    gates_t bad = {1,1,1,0};
    assert(release_ok(good));
    assert(!release_ok(bad));
    puts("15-01 OK");
    return 0;
}

