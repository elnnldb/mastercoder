//! Lab 04-01 — Slice views and mutation
//! WHY: Slices are fat pointers — views mutate underlying memory.
//! WORKED EXAMPLE: sum slice; bumpAll increments in place.
//! HARD MODE: Explain pointer vs slice vs array aloud.

const std = @import("std");
const testing = std.testing;

pub fn sum(xs: []const i32) i32 {
    var total: i32 = 0;
    for (xs) |v| total += v;
    return total;
}

pub fn bumpAll(xs: []i32, delta: i32) void {
    for (xs) |*v| v.* += delta;
}

test "slice ops" {
    var data = [_]i32{ 1, 2, 3 };
    try testing.expectEqual(@as(i32, 6), sum(data[0..]));
    bumpAll(data[0..], 1);
    try testing.expectEqual(@as(i32, 2), data[0]);
    try testing.expectEqual(@as(i32, 9), sum(&data));
}
