
.globl _asm_spill_add
.p2align 2
_asm_spill_add:
    // spill both args to stack locals, reload, add
    stp x29, x30, [sp, #-32]!
    mov x29, sp
    str x0, [x29, #16]
    str x1, [x29, #24]
    ldr x2, [x29, #16]
    ldr x3, [x29, #24]
    add x0, x2, x3
    ldp x29, x30, [sp], #32
    ret
