//! Lab 10-02 — Partial settle
//! WHY: Batch jobs need per-item settle policy.
//! WORKED EXAMPLE: [1,0,2] with inv => ok=[1,2] errors=1.
//! HARD MODE: fail-fast vs best-effort switch.

const std = @import("std");
const testing = std.testing;

pub fn invert(n: i32) !i32 {
    if (n == 0) return error.Zero;
    return n;
}

pub fn settleCount(xs: []const i32) struct { ok: usize, err: usize } {
    var ok: usize = 0;
    var err: usize = 0;
    for (xs) |v| {
        _ = invert(v) catch {
            err += 1;
            continue;
        };
        ok += 1;
    }
    return .{ .ok = ok, .err = err };
}

test "settle" {
    const xs = [_]i32{ 1, 0, 2 };
    const s = settleCount(&xs);
    try testing.expectEqual(@as(usize, 2), s.ok);
    try testing.expectEqual(@as(usize, 1), s.err);
}
