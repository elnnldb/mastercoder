
.globl _asm_index_u64
.p2align 2
_asm_index_u64:
    // x0 = base, x1 = index → return base[index]
    ldr x0, [x0, x1, lsl #3]
    ret

.globl _asm_sum_two_u64
.p2align 2
_asm_sum_two_u64:
    // return p[0] + p[1]
    ldr x1, [x0]
    ldr x2, [x0, #8]
    add x0, x1, x2
    ret
