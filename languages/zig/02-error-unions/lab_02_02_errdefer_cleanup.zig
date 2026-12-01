//! Lab 02-02 — errdefer cleanup patterns
//! WHY: Partial init must roll back on error paths only.
//! WORKED EXAMPLE: acquire two resources; second fails -> first freed.
//! HARD MODE: Contrast defer vs errdefer aloud.

const std = @import("std");
const testing = std.testing;

pub const ResError = error{ Boom };

pub fn acquirePair(allocator: std.mem.Allocator, fail_second: bool) ResError!struct { a: []u8, b: []u8 } {
    // Map allocator failure into the lab's error set (Zig 0.17+ is stricter about `try` sets).
    const a = allocator.alloc(u8, 4) catch return ResError.Boom;
    errdefer allocator.free(a);
    @memset(a, 'a');
    if (fail_second) return ResError.Boom;
    const b = allocator.alloc(u8, 4) catch return ResError.Boom;
    errdefer allocator.free(b);
    @memset(b, 'b');
    return .{ .a = a, .b = b };
}

test "errdefer frees first on boom" {
    try testing.expectError(ResError.Boom, acquirePair(testing.allocator, true));
    const pair = try acquirePair(testing.allocator, false);
    defer testing.allocator.free(pair.a);
    defer testing.allocator.free(pair.b);
    try testing.expectEqual(@as(u8, 'a'), pair.a[0]);
    try testing.expectEqual(@as(u8, 'b'), pair.b[0]);
}
