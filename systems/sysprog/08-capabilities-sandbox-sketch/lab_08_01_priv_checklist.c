/*
 * Lab 08-01 — privilege drop checklist (mental model)
 *
 * WHY: Real Linux capset/prctl are not portable to macOS. Engineers still need
 * a checklist: what ambient authority exists, what to drop, order of drops.
 *
 * WORKED EXAMPLE: score a sandbox plan struct — missing CLOEXEC or root path fails.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    int drop_root;          /* run as non-root */
    int close_inherited_fds;/* audit FDs before exec */
    int set_cloexec;        /* default CLOEXEC on new FDs */
    int chroot_or_jail;     /* filesystem view restricted */
    int no_new_privs;       /* Linux prctl sketch flag */
} sandbox_plan_t;

/* Return 1 if plan meets minimum least-privilege bar. */
int sandbox_plan_ok(const sandbox_plan_t *p) {
    if (!p) return 0;
    /* Minimum: non-root intent, CLOEXEC, FD audit. Jail strongly recommended. */
    if (!p->drop_root) return 0;
    if (!p->close_inherited_fds) return 0;
    if (!p->set_cloexec) return 0;
    return 1;
}

int sandbox_score(const sandbox_plan_t *p) {
    if (!sandbox_plan_ok(p)) return 0;
    int s = 60;
    if (p->chroot_or_jail) s += 25;
    if (p->no_new_privs) s += 15;
    return s;
}

int main(void) {
    sandbox_plan_t bad = {0};
    assert(!sandbox_plan_ok(&bad));
    sandbox_plan_t min = {.drop_root = 1, .close_inherited_fds = 1, .set_cloexec = 1};
    assert(sandbox_plan_ok(&min));
    assert(sandbox_score(&min) == 60);
    sandbox_plan_t full = min;
    full.chroot_or_jail = 1;
    full.no_new_privs = 1;
    assert(sandbox_score(&full) == 100);
    puts("08-01 OK");
    return 0;
}
