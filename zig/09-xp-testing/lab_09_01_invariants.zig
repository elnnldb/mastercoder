//! Lab 09-01 — Idempotent normalize
//! WHY: Invariants catch classes of bugs example tests miss.
//! WORKED EXAMPLE: normalize twice equals once.
//! HARD MODE: Add roundtrip encode/decode law.

const std = @import("std");
const testing = std.testing;

pub fn normalize(path: []const u8, buf: []u8) ![]u8 {
    var w: usize = 0;
    var i: usize = 0;
    if (path.len == 0) {
        if (buf.len < 1) return error.NoSpace;
        buf[0] = '/';
        return buf[0..1];
    }
    while (i < path.len) : (i += 1) {
        const c = path[i];
        if (c == '/' and w > 0 and buf[w - 1] == '/') continue;
        if (w >= buf.len) return error.NoSpace;
        buf[w] = c;
        w += 1;
    }
    if (w == 0) {
        buf[0] = '/';
        return buf[0..1];
    }
    return buf[0..w];
}

test "idempotent normalize" {
    var buf1: [64]u8 = undefined;
    var buf2: [64]u8 = undefined;
    const a = try normalize("/a//b/", buf1[0..]);
    const b = try normalize(a, buf2[0..]);
    try testing.expectEqualStrings(a, b);
}
