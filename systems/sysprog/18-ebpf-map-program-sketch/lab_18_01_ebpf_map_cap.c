/*
 * Lab 18-01 — eBPF map entry cap
 * WHY: Unbounded maps DoS the kernel; product policy caps max_entries.
 * WORKED EXAMPLE: max_entries=1024; reject create with 1<<30.
 * HARD MODE: Wipe; add key/value size product cap.
 */
#include <assert.h>
#include <stdio.h>

typedef struct { unsigned key_size; unsigned val_size; unsigned max_entries; } map_spec_t;

static int map_ok(map_spec_t m, unsigned hard_max) {
    if (m.key_size == 0 || m.val_size == 0) return 0;
    if (m.max_entries == 0 || m.max_entries > hard_max) return 0;
    return 1;
}

int main(void) {
    assert(map_ok((map_spec_t){8,8,1024}, 4096));
    assert(!map_ok((map_spec_t){8,8,1u<<30}, 4096));
    assert(!map_ok((map_spec_t){0,8,10}, 4096));
    puts("18-01 OK");
    return 0;
}
