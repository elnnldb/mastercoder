
.globl _asm_neon_vadd4
.p2align 2
_asm_neon_vadd4:
    // x0=dst, x1=a, x2=b — 4x float add
    ld1 {v0.4s}, [x1]
    ld1 {v1.4s}, [x2]
    fadd v0.4s, v0.4s, v1.4s
    st1 {v0.4s}, [x0]
    ret
