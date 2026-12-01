//! Lab 02-01 — Error sets and try/catch
//! WHY: Error unions are explicit; swallowed errors are production debt.
//! WORKED EXAMPLE: parseU8("300") -> Overflow; "x" -> Invalid.
//! HARD MODE: Merge error sets across modules; explain anyerror cost.

const std = @import("std");
const testing = std.testing;

pub const ParseError = error{ Invalid, Overflow };

pub fn parseU8(text: []const u8) ParseError!u8 {
    const n = std.fmt.parseInt(u16, text, 10) catch return ParseError.Invalid;
    if (n > 255) return ParseError.Overflow;
    return @intCast(n);
}

test "parseU8" {
    try testing.expectEqual(@as(u8, 42), try parseU8("42"));
    try testing.expectError(ParseError.Invalid, parseU8("x"));
    try testing.expectError(ParseError.Overflow, parseU8("300"));
}
