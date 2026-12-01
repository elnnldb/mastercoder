/*
 * Lab 12-02 — Classify mnemonic families
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { FAM_ALU, FAM_BRANCH, FAM_LOADSTORE, FAM_SIMD, FAM_OTHER } fam_t;

fam_t classify_mnem(const char *m) {
    if (!m) return FAM_OTHER;
    if (strcmp(m, "add") == 0 || strcmp(m, "sub") == 0 || strcmp(m, "mov") == 0 ||
        strcmp(m, "and") == 0 || strcmp(m, "orr") == 0 || strcmp(m, "eor") == 0)
        return FAM_ALU;
    if (strcmp(m, "b") == 0 || strcmp(m, "bl") == 0 || strcmp(m, "ret") == 0 ||
        strncmp(m, "b.", 2) == 0 || strcmp(m, "cbz") == 0)
        return FAM_BRANCH;
    if (strcmp(m, "ldr") == 0 || strcmp(m, "str") == 0 || strcmp(m, "ldp") == 0 ||
        strcmp(m, "stp") == 0)
        return FAM_LOADSTORE;
    if (strcmp(m, "fadd") == 0 || strcmp(m, "fmul") == 0 || strcmp(m, "ld1") == 0)
        return FAM_SIMD;
    return FAM_OTHER;
}

int main(void) {
    assert(classify_mnem("add") == FAM_ALU);
    assert(classify_mnem("bl") == FAM_BRANCH);
    assert(classify_mnem("b.eq") == FAM_BRANCH);
    assert(classify_mnem("ldr") == FAM_LOADSTORE);
    assert(classify_mnem("fadd") == FAM_SIMD);
    assert(classify_mnem("udf") == FAM_OTHER);
    puts("12-02 OK");
    return 0;
}
