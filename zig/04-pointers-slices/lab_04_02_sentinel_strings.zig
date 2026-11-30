//! Lab 04-02 — Sentinel-terminated strings
//! WHY: [:0]u8 interops with C; length excludes sentinel.
//! WORKED EXAMPLE: cstrLen("hi")=2.
//! HARD MODE: Convert slice to sentinel with allocator.

const std = @import("std");
const testing = std.testing;

pub fn cstrLen(s: [:0]const u8) usize {
    return s.len;
}

pub fn startsWithHi(s: [:0]const u8) bool {
    return std.mem.startsWith(u8, s, "hi");
}

test "sentinel" {
    const s: [:0]const u8 = "hi";
    try testing.expectEqual(@as(usize, 2), cstrLen(s));
    try testing.expect(startsWithHi(s));
}
