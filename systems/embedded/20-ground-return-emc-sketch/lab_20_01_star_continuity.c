/*
 * Lab 20-01 — Star-ground continuity checklist
 *
 * WHY: Encode a defensive layout review so open items fail closed in bring-up.
 *
 * ETHICS: Design-review teaching model only — not hardware attack guidance.
 *
 * WORKED EXAMPLE: checklist bools; pass only when all continuity items true.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

typedef struct {
    int mcu_to_star;
    int sensor_to_star;
    int motor_to_star;
    int no_daisy_chain;
    int shield_single_bond;
} star_ground_checklist_t;

int star_ground_review_pass(const star_ground_checklist_t *c) {
    if (!c) {
        return 0;
    }
    return c->mcu_to_star && c->sensor_to_star && c->motor_to_star &&
           c->no_daisy_chain && c->shield_single_bond;
}

int main(void) {
    sim_reset_all();

    star_ground_checklist_t open = {0};
    assert(!star_ground_review_pass(&open));

    star_ground_checklist_t partial = {
        .mcu_to_star = 1,
        .sensor_to_star = 1,
        .motor_to_star = 1,
        .no_daisy_chain = 0, /* motor→sensor→MCU daisy still open */
        .shield_single_bond = 1
    };
    assert(!star_ground_review_pass(&partial));

    star_ground_checklist_t ok = {
        .mcu_to_star = 1,
        .sensor_to_star = 1,
        .motor_to_star = 1,
        .no_daisy_chain = 1,
        .shield_single_bond = 1
    };
    assert(star_ground_review_pass(&ok));
    assert(!star_ground_review_pass(NULL));

    puts("20-01 OK");
    return 0;
}
