//! Lab 10-01 — Bounded retry
//! WHY: Unbounded retry amplifies outages.
//! WORKED EXAMPLE: succeed on 3rd attempt.
//! HARD MODE: Add exponential delay hook.

const std = @import("std");
const testing = std.testing;

pub fn retry(comptime attempts: u32, ctx: *u32, flaky: *const fn (*u32) anyerror![]const u8) ![]const u8 {
    var i: u32 = 0;
    var last: anyerror = error.Failed;
    while (i < attempts) : (i += 1) {
        if (flaky(ctx)) |v| return v else |err| last = err;
    }
    return last;
}

fn flakyOk(ctx: *u32) anyerror![]const u8 {
    ctx.* += 1;
    if (ctx.* < 3) return error.Transient;
    return "ok";
}

test "retry" {
    var n: u32 = 0;
    try testing.expectEqualStrings("ok", try retry(3, &n, flakyOk));
    var m: u32 = 0;
    try testing.expectError(error.Transient, retry(2, &m, flakyOk));
}
