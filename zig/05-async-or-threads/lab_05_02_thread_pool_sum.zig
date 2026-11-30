//! Lab 05-02 — Spawn/join sum
//! WHY: Manual spawn/join teaches ownership of thread lifetimes.
//! WORKED EXAMPLE: parallelSum([1,2,3,4]) with 2 workers = 10.
//! HARD MODE: Chunk remainder correctly.

const std = @import("std");
const testing = std.testing;

fn sumRange(xs: []const i32, out: *i32) void {
    var total: i32 = 0;
    for (xs) |v| total += v;
    out.* = total;
}

pub fn parallelSum(xs: []const i32) !i32 {
    if (xs.len == 0) return 0;
    if (xs.len == 1) return xs[0];
    const mid = xs.len / 2;
    var left: i32 = 0;
    var right: i32 = 0;
    const t = try std.Thread.spawn(.{}, sumRange, .{ xs[0..mid], &left });
    sumRange(xs[mid..], &right);
    t.join();
    return left + right;
}

test "parallel sum" {
    const data = [_]i32{ 1, 2, 3, 4 };
    try testing.expectEqual(@as(i32, 10), try parallelSum(&data));
}
