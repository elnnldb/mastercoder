
.globl _asm_sum8
.p2align 2
_asm_sum8:
    // sum x0..x7
    add x0, x0, x1
    add x0, x0, x2
    add x0, x0, x3
    add x0, x0, x4
    add x0, x0, x5
    add x0, x0, x6
    add x0, x0, x7
    ret
