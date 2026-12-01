
.globl _asm_add_u64
.p2align 2
_asm_add_u64:
    // x0 = a, x1 = b → x0 = a+b
    add x0, x0, x1
    ret

.globl _asm_mov_const42
.p2align 2
_asm_mov_const42:
    mov x0, #42
    ret
