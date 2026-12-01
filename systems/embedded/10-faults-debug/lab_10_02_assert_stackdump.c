/*
 * Lab 10-02 — Assert strategy + stack dump fields
 *
 * WHY: assert() that disappears in release without a breadcrumb is a footgun.
 * Prefer: log file/line → fault path → reset, with a sticky dump.
 *
 * WORKED EXAMPLE: emb_assert records site; dump lists expected fields.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    const char *file;
    int line;
    uint32_t sp;
    uint32_t pc;
    int armed;
} assert_dump_t;

static assert_dump_t dump;

void emb_assert(int cond, const char *file, int line, uint32_t sp, uint32_t pc) {
    if (cond) {
        return;
    }
    dump.file = file;
    dump.line = line;
    dump.sp = sp;
    dump.pc = pc;
    dump.armed = 1;
}

#define EMB_ASSERT(c) emb_assert((c), __FILE__, __LINE__, 0x2000FFF0u, 0x0800ABCDu)

int dump_field_count(void) {
    /* Minimal useful dump: file, line, sp, pc */
    return 4;
}

int main(void) {
    sim_reset_all();
    memset(&dump, 0, sizeof(dump));
    EMB_ASSERT(1);
    assert(!dump.armed);
    EMB_ASSERT(0);
    assert(dump.armed);
    assert(dump.line > 0);
    assert(dump.sp == 0x2000FFF0u);
    assert(dump.pc == 0x0800ABCDu);
    assert(dump_field_count() == 4);
    puts("10-02 OK");
    return 0;
}
