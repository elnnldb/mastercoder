/*
 * Lab 17-01 — seccomp syscall allowlist
 * WHY: Default-deny syscall policy shrinks kernel attack surface.
 * WORKED EXAMPLE: allow read/write/exit; deny execve.
 * HARD MODE: Wipe; arg-check open flags.
 */
#include <assert.h>
#include <stdio.h>

enum { SYS_READ=0, SYS_WRITE=1, SYS_OPEN=2, SYS_EXIT=60, SYS_EXECVE=59 };

static int allowed(int nr, const int *allow, int n) {
    for (int i = 0; i < n; i++) if (allow[i] == nr) return 1;
    return 0;
}

int main(void) {
    int allow[] = {SYS_READ, SYS_WRITE, SYS_EXIT};
    assert(allowed(SYS_READ, allow, 3));
    assert(!allowed(SYS_EXECVE, allow, 3));
    assert(!allowed(SYS_OPEN, allow, 3));
    puts("17-01 OK");
    return 0;
}
