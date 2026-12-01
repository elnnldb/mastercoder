
.globl _asm_max_u64
.p2align 2
_asm_max_u64:
    // return max(x0, x1)
    cmp x0, x1
    b.hs 1f
    mov x0, x1
1:
    ret

.globl _asm_is_zero
.p2align 2
_asm_is_zero:
    cmp x0, #0
    cset x0, eq
    ret
