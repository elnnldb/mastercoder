//! Lab 03-01 — Generic Stack(T)
//! WHY: Generics monomorphize — know allocator ownership in containers.
//! WORKED EXAMPLE: push 1,2 pop 2.
//! HARD MODE: Add peek; empty pop error.

const std = @import("std");
const testing = std.testing;

pub fn Stack(comptime T: type) type {
    return struct {
        list: std.ArrayList(T) = .empty,
        allocator: std.mem.Allocator,

        const Self = @This();

        pub fn init(allocator: std.mem.Allocator) Self {
            return .{ .allocator = allocator };
        }

        pub fn deinit(self: *Self) void {
            self.list.deinit(self.allocator);
        }

        pub fn push(self: *Self, value: T) !void {
            try self.list.append(self.allocator, value);
        }

        pub fn pop(self: *Self) !T {
            if (self.list.items.len == 0) return error.Empty;
            return self.list.pop().?;
        }
    };
}

test "stack" {
    var s = Stack(i32).init(testing.allocator);
    defer s.deinit();
    try s.push(1);
    try s.push(2);
    try testing.expectEqual(@as(i32, 2), try s.pop());
    try testing.expectEqual(@as(i32, 1), try s.pop());
    try testing.expectError(error.Empty, s.pop());
}
