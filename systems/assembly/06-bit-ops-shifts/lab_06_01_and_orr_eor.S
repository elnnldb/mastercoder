
.globl _asm_and64
.p2align 2
_asm_and64:
    and x0, x0, x1
    ret

.globl _asm_orr64
.p2align 2
_asm_orr64:
    orr x0, x0, x1
    ret

.globl _asm_eor64
.p2align 2
_asm_eor64:
    eor x0, x0, x1
    ret
