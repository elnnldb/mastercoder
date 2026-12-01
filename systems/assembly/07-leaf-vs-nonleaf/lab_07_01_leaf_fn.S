
.globl _asm_leaf_muladd
.p2align 2
_asm_leaf_muladd:
    // x0*x1 + x2  — leaf: no LR save
    mul x0, x0, x1
    add x0, x0, x2
    ret
