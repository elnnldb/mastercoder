/*
 * Lab 15-02 — deny reason
 *
 * WHY: Name the failing gate for operators.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>

static const char *deny(int cloexec, int umask_sane, int nofile, int partial_io) {
    if (!cloexec) return "need-cloexec";
    if (!umask_sane) return "need-umask";
    if (!nofile) return "need-nofile";
    if (!partial_io) return "need-partial-io";
    return "ok";
}
int main(void) {
    assert(strcmp(deny(0, 1, 1, 1), "need-cloexec") == 0);
    assert(strcmp(deny(1, 1, 1, 1), "ok") == 0);
    puts("15-02 OK");
    return 0;
}
