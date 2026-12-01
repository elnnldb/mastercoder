/*
 * Lab 04-01 — anonymous shared mmap across fork
 *
 * WHY: MAP_ANON|MAP_SHARED lets parent/child share a page without a file.
 * Mutations are visible across the fork boundary.
 *
 * WORKED EXAMPLE: child writes 0xC0FFEE; parent observes after wait.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>

uint32_t share_magic_via_mmap(void) {
    uint32_t *p = mmap(NULL, sizeof(uint32_t), PROT_READ | PROT_WRITE,
                       MAP_ANON | MAP_SHARED, -1, 0);
    assert(p != MAP_FAILED);
    *p = 0;
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        *p = 0xC0FFEEu;
        _exit(0);
    }
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    assert(WIFEXITED(status) && WEXITSTATUS(status) == 0);
    uint32_t v = *p;
    munmap(p, sizeof(uint32_t));
    return v;
}

int main(void) {
    assert(share_magic_via_mmap() == 0xC0FFEEu);
    puts("04-01 OK");
    return 0;
}
