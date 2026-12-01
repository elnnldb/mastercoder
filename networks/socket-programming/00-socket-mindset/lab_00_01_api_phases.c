/*
 * Lab 00-01 — api phases
 *
 * WHY: Name the lifecycle phases so you do not skip bind or shutdown.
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



typedef enum { CREATE=0, NAME, ESTABLISH, TRANSFER, TEARDOWN } phase_t;
static int phase_ok(phase_t p) { return p>=CREATE && p<=TEARDOWN; }
int main(void) {
    assert(phase_ok(CREATE));
    assert(phase_ok(TEARDOWN));
    assert(!phase_ok((phase_t)99));
    puts("00-01 OK");
    return 0;
}

