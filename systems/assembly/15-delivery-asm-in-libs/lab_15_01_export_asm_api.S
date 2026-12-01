
.globl _asm_lib_checksum32
.p2align 2
_asm_lib_checksum32:
    // x0=ptr, x1=len → simple additive checksum in w0
    mov w2, #0
    cbz x1, 2f
1:
    ldrb w3, [x0], #1
    add w2, w2, w3
    subs x1, x1, #1
    b.ne 1b
2:
    mov w0, w2
    ret
