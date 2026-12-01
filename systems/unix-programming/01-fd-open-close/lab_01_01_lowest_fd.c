/*
 * Lab 01-01 — lowest free fd
 *
 * WHY: Allocation prefers the lowest unused FD number.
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

static int next_fd(const int used[], int n, int soft_max) {
    for (int i = 0; i < soft_max; i++) {
        int taken = 0;
        for (int j = 0; j < n; j++) if (used[j] == i) { taken = 1; break; }
        if (!taken) return i;
    }
    return -1;
}
int main(void) {
    int used[] = {0, 1, 2, 4};
    assert(next_fd(used, 4, 16) == 3);
    puts("01-01 OK");
    return 0;
}
