//! Lab 09-02 — Fake port for tests
//! WHY: Fakes beat brittle mocks; record calls, assert behavior.
//! WORKED EXAMPLE: welcome sends expected message.
//! HARD MODE: Assert YAGNI — no mock for unused methods.

const std = @import("std");
const testing = std.testing;

pub const FakeNotifier = struct {
    last_user: []const u8 = "",
    last_msg: []const u8 = "",

    pub fn send(self: *FakeNotifier, user: []const u8, msg: []const u8) void {
        self.last_user = user;
        self.last_msg = msg;
    }
};

pub fn welcome(n: *FakeNotifier, user: []const u8, name: []const u8) void {
    var buf: [128]u8 = undefined;
    const msg = std.fmt.bufPrint(&buf, "Welcome {s}", .{name}) catch "Welcome";
    n.send(user, msg);
}

test "fake notifier" {
    var fake = FakeNotifier{};
    welcome(&fake, "u1", "Ada");
    try testing.expectEqualStrings("u1", fake.last_user);
    try testing.expectEqualStrings("Welcome Ada", fake.last_msg);
}
