/*
 * Lab 18-02 — Thread-pool graceful drain
 *
 * WHY: Killing workers mid-job loses work and can leave locks held. Drain:
 * stop enqueue, wait until queue empty + workers idle, then join.
 *
 * WORKED EXAMPLE: enqueue 1..N, request_stop, drain joins with sum == N*(N+1)/2.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <pthread.h>
#include <stdio.h>

#define CAP 16
#define NWORKERS 4
#define NITEMS 40

typedef struct {
    int buf[CAP];
    int head, tail, count;
    int stop_enqueue; /* no new work */
    int active;       /* workers currently executing a job */
    long sum;
    pthread_mutex_t mu;
    pthread_cond_t not_empty;
    pthread_cond_t not_full;
    pthread_cond_t drained;
} Pool;

static void pool_init(Pool *p) {
    p->head = p->tail = p->count = 0;
    p->stop_enqueue = 0;
    p->active = 0;
    p->sum = 0;
    pthread_mutex_init(&p->mu, NULL);
    pthread_cond_init(&p->not_empty, NULL);
    pthread_cond_init(&p->not_full, NULL);
    pthread_cond_init(&p->drained, NULL);
}

static void pool_destroy(Pool *p) {
    pthread_mutex_destroy(&p->mu);
    pthread_cond_destroy(&p->not_empty);
    pthread_cond_destroy(&p->not_full);
    pthread_cond_destroy(&p->drained);
}

/* Returns 0 on success, -1 if pool is shutting down (reject new work). */
static int pool_submit(Pool *p, int v) {
    pthread_mutex_lock(&p->mu);
    if (p->stop_enqueue) {
        pthread_mutex_unlock(&p->mu);
        return -1;
    }
    while (p->count == CAP) {
        pthread_cond_wait(&p->not_full, &p->mu);
    }
    p->buf[p->tail] = v;
    p->tail = (p->tail + 1) % CAP;
    p->count++;
    pthread_cond_signal(&p->not_empty);
    pthread_mutex_unlock(&p->mu);
    return 0;
}

static void pool_request_stop(Pool *p) {
    pthread_mutex_lock(&p->mu);
    p->stop_enqueue = 1;
    pthread_cond_broadcast(&p->not_empty); /* wake idle workers to exit */
    pthread_cond_broadcast(&p->not_full);
    pthread_mutex_unlock(&p->mu);
}

/* Block until queue empty and no worker is active. */
static void pool_wait_drained(Pool *p) {
    pthread_mutex_lock(&p->mu);
    while (p->count > 0 || p->active > 0) {
        pthread_cond_wait(&p->drained, &p->mu);
    }
    pthread_mutex_unlock(&p->mu);
}

static void *worker(void *arg) {
    Pool *p = arg;
    for (;;) {
        pthread_mutex_lock(&p->mu);
        while (p->count == 0 && !p->stop_enqueue) {
            pthread_cond_wait(&p->not_empty, &p->mu);
        }
        if (p->count == 0 && p->stop_enqueue) {
            pthread_mutex_unlock(&p->mu);
            break;
        }
        int v = p->buf[p->head];
        p->head = (p->head + 1) % CAP;
        p->count--;
        p->active++;
        pthread_cond_signal(&p->not_full);
        pthread_mutex_unlock(&p->mu);

        /* "Do work" outside the lock. */
        pthread_mutex_lock(&p->mu);
        p->sum += v;
        p->active--;
        if (p->count == 0 && p->active == 0) {
            pthread_cond_broadcast(&p->drained);
        }
        pthread_mutex_unlock(&p->mu);
    }
    return NULL;
}

int main(void) {
    Pool pool;
    pool_init(&pool);

    pthread_t workers[NWORKERS];
    for (int i = 0; i < NWORKERS; i++) {
        assert(pthread_create(&workers[i], NULL, worker, &pool) == 0);
    }

    for (int i = 1; i <= NITEMS; i++) {
        assert(pool_submit(&pool, i) == 0);
    }

    pool_request_stop(&pool);
    assert(pool_submit(&pool, 999) == -1); /* reject after stop */

    pool_wait_drained(&pool);

    for (int i = 0; i < NWORKERS; i++) {
        assert(pthread_join(workers[i], NULL) == 0);
    }

    assert(pool.sum == (long)NITEMS * (NITEMS + 1) / 2);
    pool_destroy(&pool);

    puts("18-02 OK");
    return 0;
}
