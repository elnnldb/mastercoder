//! Lab 12-01 — Public API allowlist
//! WHY: Accidental public symbols are SemVer forever.
//! WORKED EXAMPLE: unexpected names detected.
//! HARD MODE: Wire into CI zig build test.

const std = @import("std");
const testing = std.testing;

pub fn isPublic(name: []const u8) bool {
    return name.len > 0 and name[0] != '_';
}

pub fn unexpected(actual: []const []const u8, allowed: []const []const u8) usize {
    var bad: usize = 0;
    for (actual) |name| {
        if (!isPublic(name)) continue;
        var ok = false;
        for (allowed) |a| {
            if (std.mem.eql(u8, a, name)) {
                ok = true;
                break;
            }
        }
        if (!ok) bad += 1;
    }
    return bad;
}

test "api surface" {
    const actual = [_][]const u8{ "foo", "_bar", "baz" };
    const allowed = [_][]const u8{"foo"};
    try testing.expectEqual(@as(usize, 1), unexpected(&actual, &allowed));
}
