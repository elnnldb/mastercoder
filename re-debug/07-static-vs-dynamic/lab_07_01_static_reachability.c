/*
 * Lab 07-01 — Static CFG reachability
 *
 * WHY: Static analysis: can entry reach a block?
 *
 * WORKED EXAMPLE: BFS on adjacency list.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

#define N 5

int reachable(const int adj[N][N], int start, int target) {
    int seen[N] = {0}, q[N], qh = 0, qt = 0;
    seen[start] = 1;
    q[qt++] = start;
    while (qh < qt) {
        int u = q[qh++];
        if (u == target) return 1;
        for (int v = 0; v < N; v++) if (adj[u][v] && !seen[v]) {
            seen[v] = 1;
            q[qt++] = v;
        }
    }
    return 0;
}

int main(void) {
    int adj[N][N] = {{0}};
    adj[0][1] = adj[1][2] = adj[2][4] = 1;
    assert(reachable(adj, 0, 4));
    assert(!reachable(adj, 0, 3));
    puts("07-01 OK");
    return 0;
}
