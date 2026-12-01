
.globl _asm_neon_scale4
.p2align 2
_asm_neon_scale4:
    // x0=dst, x1=src, w2=scale as float bits in s0 setup
    // Alternative: pass float in s0 — Apple uses s0 for float arg0 when prototyped float.
    // Here: x2 holds float bit pattern moved into s2
    fmov s2, w2
    ld1 {v0.4s}, [x1]
    fmul v0.4s, v0.4s, v2.s[0]
    st1 {v0.4s}, [x0]
    ret
