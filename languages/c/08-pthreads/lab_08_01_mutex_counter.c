/*
 * Lab 08-01 — Mutex counter
 *
 * WHY: Lost increments under race look like heisenbugs — mutexes make the counter correct.
 *
 * WORKED EXAMPLE: N threads each add M → total N*M.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <pthread.h>
#include <stdio.h>

#define NTHREADS 4
#define PER_THREAD 10000

typedef struct {
    pthread_mutex_t mu;
    long count;
} Counter;

static void *worker(void *arg) {
    Counter *c = arg;
    for (int i = 0; i < PER_THREAD; i++) {
        pthread_mutex_lock(&c->mu);
        c->count++;
        pthread_mutex_unlock(&c->mu);
    }
    return NULL;
}

int main(void) {
    Counter c;
    pthread_mutex_init(&c.mu, NULL);
    c.count = 0;

    pthread_t th[NTHREADS];
    for (int i = 0; i < NTHREADS; i++) {
        assert(pthread_create(&th[i], NULL, worker, &c) == 0);
    }
    for (int i = 0; i < NTHREADS; i++) {
        assert(pthread_join(th[i], NULL) == 0);
    }

    assert(c.count == (long)NTHREADS * PER_THREAD);
    pthread_mutex_destroy(&c.mu);

    puts("08-01 OK");
    return 0;
}
