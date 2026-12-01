/*
 * Lab 20-02 — Return-path break detect (bool gates)
 *
 * WHY: A single broken return looks like flaky peripherals; gate the review.
 *
 * ETHICS: Defensive design-review model only — continuity bools, not EE attacks.
 *
 * WORKED EXAMPLE: path segments as AND gates; break any segment → fail.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

typedef struct {
    int connector_pin_ok;
    int cable_conductor_ok;
    int board_via_ok;
    int star_bond_ok;
} return_path_t;

int return_path_intact(const return_path_t *p) {
    if (!p) {
        return 0;
    }
    return p->connector_pin_ok && p->cable_conductor_ok && p->board_via_ok &&
           p->star_bond_ok;
}

int return_path_break_detected(const return_path_t *p) {
    return !return_path_intact(p);
}

int main(void) {
    sim_reset_all();

    return_path_t good = {1, 1, 1, 1};
    assert(return_path_intact(&good));
    assert(!return_path_break_detected(&good));

    return_path_t flex_break = {1, 0, 1, 1}; /* cable open under flex */
    assert(return_path_break_detected(&flex_break));
    assert(!return_path_intact(&flex_break));

    return_path_t via_break = {1, 1, 0, 1};
    assert(return_path_break_detected(&via_break));

    assert(return_path_break_detected(NULL));

    puts("20-02 OK");
    return 0;
}
