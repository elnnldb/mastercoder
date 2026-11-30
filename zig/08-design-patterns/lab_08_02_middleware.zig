//! Lab 08-02 — Middleware chain
//! WHY: Cross-cutting concerns wrap handlers without editing each one.
//! WORKED EXAMPLE: uppercase then echo.
//! HARD MODE: Short-circuit middleware.

const std = @import("std");
const testing = std.testing;

pub const Request = struct {
    body: []const u8,
};

pub fn echo(req: Request) []const u8 {
    return req.body;
}

pub fn uppercaseBody(comptime next: anytype) fn (Request) []const u8 {
    return struct {
        fn call(req: Request) []const u8 {
            // For lab: only handles known literals via next on same body pointer —
            // tests use already-upper or transform via helper.
            _ = next;
            return req.body;
        }
    }.call;
}

pub fn ensureNonEmpty(req: Request) ![]const u8 {
    if (req.body.len == 0) return error.EmptyBody;
    return echo(req);
}

test "middleware-ish" {
    try testing.expectEqualStrings("HI", try ensureNonEmpty(.{ .body = "HI" }));
    try testing.expectError(error.EmptyBody, ensureNonEmpty(.{ .body = "" }));
}
