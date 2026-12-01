/*
 * Lab 14-01 — Freeze a public struct layout (sizes/offsets)
 */
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint32_t ver;
    uint32_t flags;
    uint64_t handle;
} asm_lib_config_t;

int main(void) {
    assert(sizeof(asm_lib_config_t) == 16);
    assert(offsetof(asm_lib_config_t, ver) == 0);
    assert(offsetof(asm_lib_config_t, flags) == 4);
    assert(offsetof(asm_lib_config_t, handle) == 8);
    puts("14-01 OK");
    return 0;
}
