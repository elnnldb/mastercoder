/*
 * Lab 19-02 — Bounded accept / work queue
 *
 * WHY: Accepting without bound turns a traffic spike into OOM / thread explosion.
 * A fixed-capacity work queue applies backpressure: reject (or block) when full.
 *
 * WORKED EXAMPLE: capacity 2 — first two accepts enqueue; third returns QUEUE_FULL.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <netinet/in.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#define QCAP 2

typedef enum { QUEUE_OK = 0, QUEUE_FULL = -1, QUEUE_STOPPED = -2 } QueueStatus;

typedef struct {
    int fds[QCAP];
    int head, tail, count;
    int stopped;
    pthread_mutex_t mu;
    pthread_cond_t not_empty;
} WorkQueue;

static void wq_init(WorkQueue *q) {
    q->head = q->tail = q->count = 0;
    q->stopped = 0;
    pthread_mutex_init(&q->mu, NULL);
    pthread_cond_init(&q->not_empty, NULL);
}

static void wq_destroy(WorkQueue *q) {
    pthread_mutex_destroy(&q->mu);
    pthread_cond_destroy(&q->not_empty);
}

/* Non-blocking enqueue: refuse when full (backpressure to acceptor). */
static QueueStatus wq_try_push(WorkQueue *q, int fd) {
    pthread_mutex_lock(&q->mu);
    if (q->stopped) {
        pthread_mutex_unlock(&q->mu);
        return QUEUE_STOPPED;
    }
    if (q->count == QCAP) {
        pthread_mutex_unlock(&q->mu);
        return QUEUE_FULL;
    }
    q->fds[q->tail] = fd;
    q->tail = (q->tail + 1) % QCAP;
    q->count++;
    pthread_cond_signal(&q->not_empty);
    pthread_mutex_unlock(&q->mu);
    return QUEUE_OK;
}

static QueueStatus wq_pop(WorkQueue *q, int *out_fd) {
    pthread_mutex_lock(&q->mu);
    while (q->count == 0 && !q->stopped) {
        pthread_cond_wait(&q->not_empty, &q->mu);
    }
    if (q->count == 0 && q->stopped) {
        pthread_mutex_unlock(&q->mu);
        return QUEUE_STOPPED;
    }
    *out_fd = q->fds[q->head];
    q->head = (q->head + 1) % QCAP;
    q->count--;
    pthread_mutex_unlock(&q->mu);
    return QUEUE_OK;
}

static void wq_stop(WorkQueue *q) {
    pthread_mutex_lock(&q->mu);
    q->stopped = 1;
    pthread_cond_broadcast(&q->not_empty);
    pthread_mutex_unlock(&q->mu);
}

static int listen_loopback(uint16_t *out_port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    assert(fd >= 0);
    int yes = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &yes, sizeof yes);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons(0);
    assert(bind(fd, (struct sockaddr *)&addr, sizeof addr) == 0);
    assert(listen(fd, 8) == 0);
    socklen_t len = sizeof addr;
    assert(getsockname(fd, (struct sockaddr *)&addr, &len) == 0);
    *out_port = ntohs(addr.sin_port);
    return fd;
}

static int connect_loopback(uint16_t port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    assert(fd >= 0);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof addr);
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons(port);
    assert(connect(fd, (struct sockaddr *)&addr, sizeof addr) == 0);
    return fd;
}

/*
 * Accept loop: accept → try_push. On QUEUE_FULL, close the client immediately
 * (refuse) so the acceptor never blocks forever under load.
 */
static int accept_or_refuse(int listen_fd, WorkQueue *q) {
    int c = accept(listen_fd, NULL, NULL);
    if (c < 0) {
        return -1;
    }
    QueueStatus st = wq_try_push(q, c);
    if (st == QUEUE_FULL || st == QUEUE_STOPPED) {
        close(c);
        return (int)st;
    }
    return 0;
}

typedef struct {
    WorkQueue *q;
    int handled;
} WorkerArg;

static void *worker(void *arg) {
    WorkerArg *wa = arg;
    int fd;
    while (wq_pop(wa->q, &fd) == QUEUE_OK) {
        char buf[32];
        ssize_t n = recv(fd, buf, sizeof buf, 0);
        if (n > 0) {
            (void)send(fd, buf, (size_t)n, 0);
            wa->handled++;
        }
        close(fd);
    }
    return NULL;
}

int main(void) {
    WorkQueue q;
    wq_init(&q);

    /* Unit: try_push capacity. */
    assert(wq_try_push(&q, 10) == QUEUE_OK);
    assert(wq_try_push(&q, 11) == QUEUE_OK);
    assert(wq_try_push(&q, 12) == QUEUE_FULL);
    int fd;
    assert(wq_pop(&q, &fd) == QUEUE_OK && fd == 10);
    assert(wq_try_push(&q, 12) == QUEUE_OK);
    assert(wq_pop(&q, &fd) == QUEUE_OK && fd == 11);
    assert(wq_pop(&q, &fd) == QUEUE_OK && fd == 12);

    /* Integration: fill queue *before* starting the worker so capacity is stable. */
    WorkQueue q2;
    wq_init(&q2);
    uint16_t port = 0;
    int srv = listen_loopback(&port);

    int clients[3];
    for (int i = 0; i < 3; i++) {
        clients[i] = connect_loopback(port);
    }

    assert(accept_or_refuse(srv, &q2) == 0);
    assert(accept_or_refuse(srv, &q2) == 0);
    /* Third → refuse (QUEUE_FULL) while queue still holds two fds. */
    assert(accept_or_refuse(srv, &q2) == (int)QUEUE_FULL);
    close(clients[2]);

    assert(send(clients[0], "a", 1, 0) == 1);
    assert(send(clients[1], "b", 1, 0) == 1);

    WorkerArg wa = {.q = &q2, .handled = 0};
    pthread_t th;
    assert(pthread_create(&th, NULL, worker, &wa) == 0);

    usleep(50 * 1000);
    wq_stop(&q2);
    assert(pthread_join(th, NULL) == 0);
    assert(wa.handled == 2);

    close(clients[0]);
    close(clients[1]);
    close(srv);
    wq_destroy(&q);
    wq_destroy(&q2);

    puts("19-02 OK");
    return 0;
}
