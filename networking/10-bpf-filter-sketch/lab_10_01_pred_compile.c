/*
 * Lab 10-01 — Simple BPF-like predicate compile
 *
 * WHY: Compile predicates on packet structs (not kernel BPF bytecode).
 *
 * WORKED EXAMPLE: Match proto + dport.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { uint8_t proto; uint16_t sport, dport; uint32_t sip, dip; } pkt_t;

typedef enum { OP_TRUE, OP_PROTO_EQ, OP_DPORT_EQ, OP_AND } op_t;
typedef struct { op_t op; uint32_t imm; int left, right; } node_t;

int eval(const node_t *prog, int i, const pkt_t *p) {
    const node_t *n = &prog[i];
    switch (n->op) {
    case OP_TRUE: return 1;
    case OP_PROTO_EQ: return p->proto == (uint8_t)n->imm;
    case OP_DPORT_EQ: return p->dport == (uint16_t)n->imm;
    case OP_AND: return eval(prog, n->left, p) && eval(prog, n->right, p);
    }
    return 0;
}

int main(void) {
    /* and(proto==17, dport==53) */
    node_t prog[] = {
        {OP_PROTO_EQ, 17, 0, 0},
        {OP_DPORT_EQ, 53, 0, 0},
        {OP_AND, 0, 0, 1},
    };
    pkt_t dns = {17, 40000, 53, 1, 2};
    pkt_t http = {6, 40000, 80, 1, 2};
    assert(eval(prog, 2, &dns) == 1);
    assert(eval(prog, 2, &http) == 0);
    puts("10-01 OK");
    return 0;
}
