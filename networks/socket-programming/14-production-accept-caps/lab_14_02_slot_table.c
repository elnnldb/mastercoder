/*
 * Lab 14-02 — slot table
 *
 * WHY: Connection table full → refuse.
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



static int admit(int used, int max) { return used < max; }
int main(void) {
    assert(admit(0, 1));
    assert(!admit(1, 1));
    puts("14-02 OK");
    return 0;
}

