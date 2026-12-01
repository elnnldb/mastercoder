//! Lab 03-02 — anytype min/max
//! WHY: anytype is ad-hoc polymorphism; constraints live in the body.
//! WORKED EXAMPLE: max(3,7)=7; min on floats.
//! HARD MODE: Add compileError when type has no < operator.

const std = @import("std");
const testing = std.testing;

pub fn max(a: anytype, b: @TypeOf(a)) @TypeOf(a) {
    return if (a > b) a else b;
}

pub fn min(a: anytype, b: @TypeOf(a)) @TypeOf(a) {
    return if (a < b) a else b;
}

test "minmax" {
    try testing.expectEqual(@as(i32, 7), max(@as(i32, 3), 7));
    try testing.expectEqual(@as(f32, 1.5), min(@as(f32, 1.5), 2.5));
}
