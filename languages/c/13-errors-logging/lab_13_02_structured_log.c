/*
 * Lab 13-02 — Structured logging
 *
 * WHY: key=value logs are grep/index friendly — level filters keep hot paths quiet.
 *
 * WORKED EXAMPLE: log_infof captures into buffer; level filter drops DEBUG.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

typedef enum { LOG_ERROR, LOG_WARN, LOG_INFO, LOG_DEBUG } LogLevel;

typedef struct {
    LogLevel min_level;
    char buf[256];
    size_t len;
} Logger;

void log_reset(Logger *l) {
    l->buf[0] = '\0';
    l->len = 0;
}

void log_emit(Logger *l, LogLevel level, const char *msg) {
    if (level > l->min_level) {
        return;
    }
    const char *lvl = "?";
    switch (level) {
    case LOG_ERROR:
        lvl = "error";
        break;
    case LOG_WARN:
        lvl = "warn";
        break;
    case LOG_INFO:
        lvl = "info";
        break;
    case LOG_DEBUG:
        lvl = "debug";
        break;
    }
    int n = snprintf(l->buf + l->len, sizeof l->buf - l->len, "level=%s msg=%s\n", lvl, msg);
    if (n > 0) {
        l->len += (size_t)n;
        if (l->len >= sizeof l->buf) {
            l->len = sizeof l->buf - 1;
        }
    }
}

void log_infof(Logger *l, const char *fmt, ...) {
    char msg[128];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(msg, sizeof msg, fmt, ap);
    va_end(ap);
    log_emit(l, LOG_INFO, msg);
}

int main(void) {
    Logger l = {.min_level = LOG_INFO};
    log_reset(&l);
    log_emit(&l, LOG_DEBUG, "secret-noise");
    assert(l.len == 0);
    log_infof(&l, "user=%s ok=%d", "ada", 1);
    assert(strstr(l.buf, "level=info"));
    assert(strstr(l.buf, "user=ada"));
    /* Hygiene reminder: never put passwords in msg. */

    puts("13-02 OK");
    return 0;
}
