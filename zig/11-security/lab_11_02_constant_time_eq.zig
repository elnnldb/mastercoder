//! Lab 11-02 — Constant-time compare sketch
//! WHY: Early-exit compares leak secrets via timing.
//! WORKED EXAMPLE: ctEq equal/unequal; length mismatch false.
//! HARD MODE: Discuss crypto lib usage in real systems.

const std = @import("std");
const testing = std.testing;

pub fn ctEq(a: []const u8, b: []const u8) bool {
    if (a.len != b.len) return false;
    var diff: u8 = 0;
    for (a, b) |x, y| diff |= x ^ y;
    return diff == 0;
}

test "ctEq" {
    try testing.expect(ctEq("secret", "secret"));
    try testing.expect(!ctEq("secret", "secreT"));
    try testing.expect(!ctEq("ab", "abc"));
}
