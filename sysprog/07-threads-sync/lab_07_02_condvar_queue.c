/*
 * Lab 07-02 — condvar bounded queue
 *
 * WHY: Producer/consumer needs waiting, not spinning. Condvars can spuriously
 * wake — always wait in a while loop checking the predicate.
 *
 * WORKED EXAMPLE: produce 1..N, consume sum == N*(N+1)/2.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdint.h>

#define QCAP 8
#define NITEM 50

typedef struct {
    pthread_mutex_t mu;
    pthread_cond_t not_empty;
    pthread_cond_t not_full;
    int data[QCAP];
    int head, tail, count;
    int done;
} queue_t;

static void q_push(queue_t *q, int v) {
    pthread_mutex_lock(&q->mu);
    while (q->count == QCAP) pthread_cond_wait(&q->not_full, &q->mu);
    q->data[q->tail] = v;
    q->tail = (q->tail + 1) % QCAP;
    q->count++;
    pthread_cond_signal(&q->not_empty);
    pthread_mutex_unlock(&q->mu);
}

static int q_pop(queue_t *q, int *out) {
    pthread_mutex_lock(&q->mu);
    while (q->count == 0 && !q->done) pthread_cond_wait(&q->not_empty, &q->mu);
    if (q->count == 0 && q->done) {
        pthread_mutex_unlock(&q->mu);
        return 0;
    }
    *out = q->data[q->head];
    q->head = (q->head + 1) % QCAP;
    q->count--;
    pthread_cond_signal(&q->not_full);
    pthread_mutex_unlock(&q->mu);
    return 1;
}

static void *producer(void *arg) {
    queue_t *q = arg;
    for (int i = 1; i <= NITEM; i++) q_push(q, i);
    pthread_mutex_lock(&q->mu);
    q->done = 1;
    pthread_cond_broadcast(&q->not_empty);
    pthread_mutex_unlock(&q->mu);
    return NULL;
}

typedef struct {
    queue_t *q;
    int64_t sum;
} cons_arg_t;

static void *consumer2(void *arg) {
    cons_arg_t *ca = arg;
    int v;
    while (q_pop(ca->q, &v)) ca->sum += v;
    return NULL;
}

int64_t run_pc(void) {
    queue_t q;
    pthread_mutex_init(&q.mu, NULL);
    pthread_cond_init(&q.not_empty, NULL);
    pthread_cond_init(&q.not_full, NULL);
    q.head = q.tail = q.count = q.done = 0;
    cons_arg_t ca = {.q = &q, .sum = 0};
    pthread_t tp, tc;
    assert(pthread_create(&tp, NULL, producer, &q) == 0);
    assert(pthread_create(&tc, NULL, consumer2, &ca) == 0);
    assert(pthread_join(tp, NULL) == 0);
    assert(pthread_join(tc, NULL) == 0);
    pthread_mutex_destroy(&q.mu);
    pthread_cond_destroy(&q.not_empty);
    pthread_cond_destroy(&q.not_full);
    return ca.sum;
}

int main(void) {
    assert(run_pc() == (int64_t)NITEM * (NITEM + 1) / 2);
    puts("07-02 OK");
    return 0;
}
