
.globl _asm_double_via_add
.p2align 2
_asm_double_via_add:
    // nonleaf: call asm_add_local(x0,x0)
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    mov x1, x0
    bl _asm_add_local
    ldp x29, x30, [sp], #16
    ret

.globl _asm_add_local
.p2align 2
_asm_add_local:
    add x0, x0, x1
    ret
