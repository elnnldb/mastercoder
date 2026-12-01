/*
 * Lab 15-02 — fail closed
 *
 * WHY: Default deny release.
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



static int ship(int approved) { return approved; }
int main(void) {
    assert(!ship(0));
    assert(ship(1));
    puts("15-02 OK");
    return 0;
}

