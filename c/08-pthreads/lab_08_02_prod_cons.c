/*
 * Lab 08-02 — Producer / consumer
 *
 * WHY: Queues need condvars for empty/full — busy-waiting burns CPU and still races.
 *
 * WORKED EXAMPLE: Producer pushes 1..N; consumer sums them.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <pthread.h>
#include <stdio.h>

#define CAP 8
#define NITEMS 50

typedef struct {
    int buf[CAP];
    int head, tail, count;
    int done;
    pthread_mutex_t mu;
    pthread_cond_t not_empty;
    pthread_cond_t not_full;
} Queue;

static void q_init(Queue *q) {
    q->head = q->tail = q->count = 0;
    q->done = 0;
    pthread_mutex_init(&q->mu, NULL);
    pthread_cond_init(&q->not_empty, NULL);
    pthread_cond_init(&q->not_full, NULL);
}

static void q_destroy(Queue *q) {
    pthread_mutex_destroy(&q->mu);
    pthread_cond_destroy(&q->not_empty);
    pthread_cond_destroy(&q->not_full);
}

static void q_push(Queue *q, int v) {
    pthread_mutex_lock(&q->mu);
    while (q->count == CAP) {
        pthread_cond_wait(&q->not_full, &q->mu);
    }
    q->buf[q->tail] = v;
    q->tail = (q->tail + 1) % CAP;
    q->count++;
    pthread_cond_signal(&q->not_empty);
    pthread_mutex_unlock(&q->mu);
}

/* Returns 0 and sets *out, or -1 if done and empty. */
static int q_pop(Queue *q, int *out) {
    pthread_mutex_lock(&q->mu);
    while (q->count == 0 && !q->done) {
        pthread_cond_wait(&q->not_empty, &q->mu);
    }
    if (q->count == 0 && q->done) {
        pthread_mutex_unlock(&q->mu);
        return -1;
    }
    *out = q->buf[q->head];
    q->head = (q->head + 1) % CAP;
    q->count--;
    pthread_cond_signal(&q->not_full);
    pthread_mutex_unlock(&q->mu);
    return 0;
}

static void *producer(void *arg) {
    Queue *q = arg;
    for (int i = 1; i <= NITEMS; i++) {
        q_push(q, i);
    }
    pthread_mutex_lock(&q->mu);
    q->done = 1;
    pthread_cond_broadcast(&q->not_empty);
    pthread_mutex_unlock(&q->mu);
    return NULL;
}

typedef struct {
    Queue *q;
    long sum;
} ConsumerArg;

static void *consumer_sum(void *arg) {
    ConsumerArg *ca = arg;
    int v;
    while (q_pop(ca->q, &v) == 0) {
        ca->sum += v;
    }
    return NULL;
}

int main(void) {
    Queue q;
    q_init(&q);
    ConsumerArg ca = {.q = &q, .sum = 0};
    pthread_t tp, tc;
    assert(pthread_create(&tp, NULL, producer, &q) == 0);
    assert(pthread_create(&tc, NULL, consumer_sum, &ca) == 0);
    assert(pthread_join(tp, NULL) == 0);
    assert(pthread_join(tc, NULL) == 0);
    assert(ca.sum == (long)NITEMS * (NITEMS + 1) / 2);
    q_destroy(&q);

    puts("08-02 OK");
    return 0;
}
