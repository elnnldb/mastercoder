
.globl _asm_public_add
.p2align 2
_asm_public_add:
    add x0, x0, x1
    ret

// file-local helper (not .globl)
_asm_hidden_helper:
    mov x0, #1
    ret
