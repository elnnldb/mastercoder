/*
 * Lab 00-02 — AT&T vs Intel operand order
 *
 * WHY: Tool dumps flip syntax; you must not swap src/dst mentally.
 * WORKED EXAMPLE: Normalize a pseudo-op to (src, dst) pair.
 * HARD MODE: Convert five dump lines blind.
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct { char src[8]; char dst[8]; } op_pair_t;

/* att:  mov src, dst   | intel: mov dst, src  — we store canonical (src,dst) */
int parse_mov(const char *syntax, const char *a, const char *b, op_pair_t *o) {
    if (!syntax || !a || !b || !o) return -1;
    if (strcmp(syntax, "att") == 0) {
        snprintf(o->src, sizeof o->src, "%s", a);
        snprintf(o->dst, sizeof o->dst, "%s", b);
        return 0;
    }
    if (strcmp(syntax, "intel") == 0) {
        snprintf(o->src, sizeof o->src, "%s", b);
        snprintf(o->dst, sizeof o->dst, "%s", a);
        return 0;
    }
    return -1;
}

int main(void) {
    op_pair_t p;
    assert(parse_mov("att", "x1", "x0", &p) == 0);
    assert(strcmp(p.src, "x1") == 0 && strcmp(p.dst, "x0") == 0);
    assert(parse_mov("intel", "x0", "x1", &p) == 0);
    assert(strcmp(p.src, "x1") == 0 && strcmp(p.dst, "x0") == 0);
    assert(parse_mov("weird", "a", "b", &p) != 0);
    puts("00-02 OK");
    return 0;
}
