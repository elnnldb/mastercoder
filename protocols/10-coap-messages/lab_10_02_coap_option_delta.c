/*
 * Lab 10-02 — CoAP option delta sketch
 *
 * WHY: Options are delta-encoded from previous option number.
 *
 * WORKED EXAMPLE: Uri-Path (11) then Uri-Path again → delta 0.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

static int option_number(int prev, int delta) {
    if (delta < 0) return -1;
    return prev + delta;
}

static int encode_delta(int prev, int next) {
    if (next < prev) return -1;
    return next - prev;
}

int main(void) {
    int n1 = option_number(0, 11); /* Uri-Path */
    assert(n1 == 11);
    assert(encode_delta(11, 11) == 0); /* second Uri-Path */
    assert(option_number(11, 3) == 14); /* Content-Format often 12; just math */
    assert(encode_delta(11, 10) < 0);
    puts("10-02 OK");
    return 0;
}
