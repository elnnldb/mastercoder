/*
 * Lab 11-02 — Idle timeout budget
 *
 * WHY: Connections die without traffic; retries need a hard budget.
 *
 * WORKED EXAMPLE: idle if now-last > timeout; retries exhausted at 3.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

static int is_idle(long now_ms, long last_ms, long timeout_ms) {
    return (now_ms - last_ms) > timeout_ms;
}

static int can_retry(int attempts, int max_attempts) {
    return attempts < max_attempts;
}

int main(void) {
    assert(is_idle(5000, 1000, 3000));
    assert(!is_idle(2000, 1000, 3000));
    assert(can_retry(0, 3) && can_retry(2, 3));
    assert(!can_retry(3, 3));
    puts("11-02 OK");
    return 0;
}
