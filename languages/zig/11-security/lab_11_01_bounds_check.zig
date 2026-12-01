//! Lab 11-01 — Bounded parse
//! WHY: Unbounded input = DoS.
//! WORKED EXAMPLE: reject oversize; accept small kv.
//! HARD MODE: Cap pair count separately from bytes.

const std = @import("std");
const testing = std.testing;

pub const ParseErr = error{ TooLarge, Invalid };

pub fn parseKV(raw: []const u8, max_len: usize) ParseErr!usize {
    if (raw.len > max_len) return ParseErr.TooLarge;
    if (raw.len == 0) return 0;
    var count: usize = 0;
    var it = std.mem.splitScalar(u8, raw, '&');
    while (it.next()) |part| {
        if (std.mem.indexOfScalar(u8, part, '=') == null) return ParseErr.Invalid;
        count += 1;
    }
    return count;
}

test "bounded parse" {
    try testing.expectEqual(@as(usize, 2), try parseKV("a=1&b=2", 64));
    try testing.expectError(ParseErr.TooLarge, parseKV("a=1&b=2", 3));
    try testing.expectError(ParseErr.Invalid, parseKV("abc", 64));
}
