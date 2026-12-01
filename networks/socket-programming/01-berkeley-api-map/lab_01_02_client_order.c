/*
 * Lab 01-02 — client order
 *
 * WHY: Client needs connect before send on TCP.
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



static int client_order_ok(const char *steps[], int n) {
    const char *need[] = {"socket","connect","send"};
    if (n < 3) return 0;
    for (int i=0;i<3;i++) if (strcmp(steps[i], need[i])!=0) return 0;
    return 1;
}
int main(void) {
    const char *ok[] = {"socket","connect","send"};
    assert(client_order_ok(ok, 3));
    puts("01-02 OK");
    return 0;
}

