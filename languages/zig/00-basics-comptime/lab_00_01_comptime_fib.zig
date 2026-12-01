//! Lab 00-01 — Comptime Fibonacci & type info
//! WHY: Comptime is Zig's superpower — wrong mental model = runtime bloat.
//! WORKED EXAMPLE: fib(10)=55 at comptime; typeName(u32) known.
//! HARD MODE: Wipe; rebuild; explain what must be comptime-known.

const std = @import("std");
const testing = std.testing;

pub fn fib(n: u32) u32 {
    if (n < 2) return n;
    var a: u32 = 0;
    var b: u32 = 1;
    var i: u32 = 2;
    while (i <= n) : (i += 1) {
        const next = a + b;
        a = b;
        b = next;
    }
    return b;
}

pub fn isUnsignedInt(comptime T: type) bool {
    return @typeInfo(T) == .int and @typeInfo(T).int.signedness == .unsigned;
}

test "comptime fib" {
    try testing.expectEqual(@as(u32, 55), comptime fib(10));
    try testing.expect(comptime isUnsignedInt(u32));
    try testing.expect(!comptime isUnsignedInt(i32));
}
