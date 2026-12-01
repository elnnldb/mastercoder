/*
 * Lab 12-02 — event-loop dispatch sketch
 *
 * WHY: One thread multiplexes many ready FDs via a reactor. Dispatch table
 * maps event kinds to handlers — the core of nonblocking servers.
 *
 * WORKED EXAMPLE: queue three events; dispatch increments per-type counters.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

enum { EV_ACCEPT = 1, EV_READ = 2, EV_WRITE = 3 };

typedef struct {
    int accepts;
    int reads;
    int writes;
} loop_stats_t;

typedef void (*handler_fn)(loop_stats_t *st);

static void on_accept(loop_stats_t *st) { st->accepts++; }
static void on_read(loop_stats_t *st) { st->reads++; }
static void on_write(loop_stats_t *st) { st->writes++; }

static handler_fn lookup(int kind) {
    switch (kind) {
    case EV_ACCEPT: return on_accept;
    case EV_READ: return on_read;
    case EV_WRITE: return on_write;
    default: return NULL;
    }
}

void dispatch_all(const int *kinds, int n, loop_stats_t *st) {
    for (int i = 0; i < n; i++) {
        handler_fn h = lookup(kinds[i]);
        if (h) h(st);
    }
}

int main(void) {
    loop_stats_t st;
    memset(&st, 0, sizeof st);
    int kinds[] = {EV_ACCEPT, EV_READ, EV_READ, EV_WRITE, EV_ACCEPT};
    dispatch_all(kinds, 5, &st);
    assert(st.accepts == 2);
    assert(st.reads == 2);
    assert(st.writes == 1);
    puts("12-02 OK");
    return 0;
}
