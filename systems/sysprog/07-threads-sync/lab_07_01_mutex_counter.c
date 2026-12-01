/*
 * Lab 07-01 — mutex counter
 *
 * WHY: Concurrent increments without a mutex lose updates. Production counters
 * either lock or use atomics with a clear memory model.
 *
 * WORKED EXAMPLE: 4 threads × 10000 increments → exactly 40000.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdint.h>

typedef struct {
    pthread_mutex_t mu;
    int64_t value;
} counter_t;

static void *worker(void *arg) {
    counter_t *c = arg;
    for (int i = 0; i < 10000; i++) {
        pthread_mutex_lock(&c->mu);
        c->value++;
        pthread_mutex_unlock(&c->mu);
    }
    return NULL;
}

int64_t run_mutex_counter(void) {
    counter_t c;
    pthread_mutex_init(&c.mu, NULL);
    c.value = 0;
    pthread_t th[4];
    for (int i = 0; i < 4; i++) assert(pthread_create(&th[i], NULL, worker, &c) == 0);
    for (int i = 0; i < 4; i++) assert(pthread_join(th[i], NULL) == 0);
    int64_t v = c.value;
    pthread_mutex_destroy(&c.mu);
    return v;
}

int main(void) {
    assert(run_mutex_counter() == 40000);
    puts("07-01 OK");
    return 0;
}
