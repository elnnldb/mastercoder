/*
 * Lab 00-02 — Hypothesis table
 *
 * WHY: Track hypotheses as data: claim → test → result.
 *
 * WORKED EXAMPLE: Mark ruled-out vs confirmed.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { H_OPEN, H_RULED_OUT, H_CONFIRMED } hstat_t;
typedef struct { const char *claim; hstat_t st; } hyp_t;

void rule_out(hyp_t *h) { h->st = H_RULED_OUT; }
void confirm(hyp_t *h) { h->st = H_CONFIRMED; }

int count_open(const hyp_t *h, int n) {
    int c = 0;
    for (int i = 0; i < n; i++) if (h[i].st == H_OPEN) c++;
    return c;
}

int main(void) {
    hyp_t hs[] = {
        {"null deref", H_OPEN},
        {"off-by-one", H_OPEN},
        {"race", H_OPEN},
    };
    rule_out(&hs[0]);
    confirm(&hs[1]);
    assert(count_open(hs, 3) == 1);
    assert(hs[1].st == H_CONFIRMED);
    puts("00-02 OK");
    return 0;
}
