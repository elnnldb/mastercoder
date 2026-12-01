
.globl _asm_pair_sum
.p2align 2
_asm_pair_sum:
    // struct { uint64_t x,y; } in x0,x1 → return x+y in x0
    add x0, x0, x1
    ret

.globl _asm_neg_i64
.p2align 2
_asm_neg_i64:
    neg x0, x0
    ret
