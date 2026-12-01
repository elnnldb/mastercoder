
.globl _asm_lsl
.p2align 2
_asm_lsl:
    lsl x0, x0, x1
    ret

.globl _asm_lsr
.p2align 2
_asm_lsr:
    lsr x0, x0, x1
    ret

.globl _asm_asr
.p2align 2
_asm_asr:
    asr x0, x0, x1
    ret
