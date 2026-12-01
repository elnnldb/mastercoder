//! Lab 01-02 — GPA leak detection discipline
//! WHY: testing.allocator fails tests on leaks — treat that as a feature.
//! WORKED EXAMPLE: dupAndLen copies then frees; no leak.
//! HARD MODE: Intentionally leak; watch test fail; fix.

const std = @import("std");
const testing = std.testing;

pub fn dupAndLen(allocator: std.mem.Allocator, src: []const u8) !usize {
    const copy = try allocator.dupe(u8, src);
    defer allocator.free(copy);
    return copy.len;
}

test "no leak on dup" {
    try testing.expectEqual(@as(usize, 5), try dupAndLen(testing.allocator, "hello"));
}
