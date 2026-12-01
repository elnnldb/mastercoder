/*
 * Lab 09-02 — Block / grid mapping (host)
 *
 * WHY: global_id = block_id * block_dim + thread_id. Cover N elements.
 *
 * WORKED EXAMPLE: N=1000, block=256 → 4 blocks.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

static int blocks_needed(int n, int block_dim) {
    if (block_dim <= 0) return -1;
    return (n + block_dim - 1) / block_dim;
}

static int global_id(int block_id, int thread_id, int block_dim) {
    return block_id * block_dim + thread_id;
}

static int in_range(int gid, int n) { return gid >= 0 && gid < n; }

int main(void) {
    assert(blocks_needed(1000, 256) == 4);
    assert(global_id(1, 5, 256) == 261);
    assert(in_range(999, 1000));
    assert(!in_range(1000, 1000));
    assert(blocks_needed(10, 0) < 0);

    puts("09-02 OK");
    return 0;
}
