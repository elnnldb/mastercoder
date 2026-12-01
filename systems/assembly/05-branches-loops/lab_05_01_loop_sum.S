
.globl _asm_sum_n
.p2align 2
_asm_sum_n:
    // sum 1..n (n in x0); if n==0 return 0
    mov x1, x0          // n
    mov x0, #0          // acc
    cbz x1, 2f
1:
    add x0, x0, x1
    subs x1, x1, #1
    b.ne 1b
2:
    ret
