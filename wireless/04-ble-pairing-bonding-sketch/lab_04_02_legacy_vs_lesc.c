/*
 * Lab 04-02 — Legacy vs LE Secure Connections flags
 *
 * WHY: Auth method selection is capability bits — know the matrix, never crack keys.
 *
 * WORKED EXAMPLE: classify IO caps → method label.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef enum { IO_DISPLAY_ONLY, IO_DISPLAY_YESNO, IO_KEYBOARD_ONLY, IO_NO_INPUT, IO_KEYBOARD_DISPLAY } io_cap_t;

const char *auth_method(int lesc, io_cap_t initiator, io_cap_t responder) {
    (void)initiator;
    if (!lesc) return "LegacyJustWorksOrPasskey"; /* sketch label */
    if (initiator == IO_NO_INPUT && responder == IO_NO_INPUT) return "LESC_JustWorks";
    if (initiator == IO_KEYBOARD_DISPLAY || responder == IO_KEYBOARD_DISPLAY) return "LESC_NumericComparisonOrPasskey";
    return "LESC_JustWorks";
}

int main(void) {
    sim_reset_all();
    assert(strcmp(auth_method(0, IO_NO_INPUT, IO_NO_INPUT), "LegacyJustWorksOrPasskey") == 0);
    assert(strcmp(auth_method(1, IO_NO_INPUT, IO_NO_INPUT), "LESC_JustWorks") == 0);
    assert(strcmp(auth_method(1, IO_KEYBOARD_DISPLAY, IO_DISPLAY_YESNO),
                  "LESC_NumericComparisonOrPasskey") == 0);
    puts("04-02 OK");
    return 0;
}
