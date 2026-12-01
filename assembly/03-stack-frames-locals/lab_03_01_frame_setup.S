
.globl _asm_frame_identity
.p2align 2
_asm_frame_identity:
    // classic prologue/epilogue; return arg unchanged
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    // x0 already holds the value
    ldp x29, x30, [sp], #16
    ret
