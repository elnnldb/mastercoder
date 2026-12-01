/*
 * Lab 12-01 — thread-per-connection sketch
 *
 * WHY: Classic model: accept → spawn thread → handle → join/detach. Simple,
 * but thread cost and unbounded accepts hurt under load. Sketch with a fake
 * "connection" queue — no real sockets required for the test contract.
 *
 * WORKED EXAMPLE: N fake conns processed; each increments a shared counter.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>

typedef struct {
    int id;
    pthread_mutex_t *mu;
    int *handled;
} conn_t;

static void *handle_conn(void *arg) {
    conn_t *c = arg;
    pthread_mutex_lock(c->mu);
    (*c->handled)++;
    pthread_mutex_unlock(c->mu);
    free(c);
    return NULL;
}

int run_thread_per_conn(int n) {
    pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
    int handled = 0;
    pthread_t *ths = calloc((size_t)n, sizeof(pthread_t));
    assert(ths);
    for (int i = 0; i < n; i++) {
        conn_t *c = malloc(sizeof *c);
        assert(c);
        c->id = i;
        c->mu = &mu;
        c->handled = &handled;
        assert(pthread_create(&ths[i], NULL, handle_conn, c) == 0);
    }
    for (int i = 0; i < n; i++) assert(pthread_join(ths[i], NULL) == 0);
    free(ths);
    pthread_mutex_destroy(&mu);
    return handled;
}

int main(void) {
    assert(run_thread_per_conn(20) == 20);
    puts("12-01 OK");
    return 0;
}
