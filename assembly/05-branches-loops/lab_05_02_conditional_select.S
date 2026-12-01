
.globl _asm_abs_i64
.p2align 2
_asm_abs_i64:
    cmp x0, #0
    cneg x0, x0, lt
    ret

.globl _asm_clamp_u64
.p2align 2
_asm_clamp_u64:
    // clamp x0 into [x1, x2]
    cmp x0, x1
    csel x0, x1, x0, lo
    cmp x0, x2
    csel x0, x2, x0, hi
    ret
