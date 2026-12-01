
.globl _asm_load_u32
.p2align 2
_asm_load_u32:
    // x0 = ptr → return *ptr zero-extended
    ldr w0, [x0]
    ret

.globl _asm_store_u32
.p2align 2
_asm_store_u32:
    // x0 = ptr, w1 = value
    str w1, [x0]
    ret
