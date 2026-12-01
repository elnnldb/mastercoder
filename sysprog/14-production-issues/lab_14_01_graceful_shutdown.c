/*
 * Lab 14-01 — graceful shutdown flag
 *
 * WHY: SIGTERM should stop accepting new work and drain in-flight items.
 * A atomic/flag + drain loop is the portable core of graceful shutdown.
 *
 * WORKED EXAMPLE: queue has 3 jobs; shutdown set; drain processes all then stops.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdatomic.h>

typedef struct {
    atomic_int shutting_down;
    int pending;
    int processed;
} server_t;

void server_request_shutdown(server_t *s) {
    atomic_store(&s->shutting_down, 1);
}

int server_accepting(const server_t *s) {
    return !atomic_load(&s->shutting_down);
}

void server_enqueue(server_t *s) {
    if (!server_accepting(s)) return;
    s->pending++;
}

void server_drain_once(server_t *s) {
    if (s->pending > 0) {
        s->pending--;
        s->processed++;
    }
}

void server_drain_all(server_t *s) {
    while (s->pending > 0) server_drain_once(s);
}

int main(void) {
    server_t s;
    atomic_init(&s.shutting_down, 0);
    s.pending = 0;
    s.processed = 0;
    server_enqueue(&s);
    server_enqueue(&s);
    server_enqueue(&s);
    assert(s.pending == 3);
    server_request_shutdown(&s);
    assert(!server_accepting(&s));
    server_enqueue(&s); /* ignored */
    assert(s.pending == 3);
    server_drain_all(&s);
    assert(s.pending == 0);
    assert(s.processed == 3);
    puts("14-01 OK");
    return 0;
}
