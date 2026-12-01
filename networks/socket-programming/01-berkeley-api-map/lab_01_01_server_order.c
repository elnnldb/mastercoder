/*
 * Lab 01-01 — server order
 *
 * WHY: Server call order is bind before listen before accept.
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



static int server_order_ok(const char *steps[], int n) {
    const char *need[] = {"socket","bind","listen","accept"};
    if (n < 4) return 0;
    for (int i=0;i<4;i++) if (strcmp(steps[i], need[i])!=0) return 0;
    return 1;
}
int main(void) {
    const char *ok[] = {"socket","bind","listen","accept"};
    const char *bad[] = {"socket","listen","bind","accept"};
    assert(server_order_ok(ok, 4));
    assert(!server_order_ok(bad, 4));
    puts("01-01 OK");
    return 0;
}

