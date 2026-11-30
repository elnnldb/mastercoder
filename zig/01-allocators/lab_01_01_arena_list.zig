//! Lab 01-01 — ArenaAllocator + ArrayList
//! WHY: Arena makes bulk free trivial; wrong allocator = use-after-free.
//! WORKED EXAMPLE: append 1..3 then join sums to 6.
//! HARD MODE: Rebuild; explain arena lifetime vs GPA.

const std = @import("std");
const testing = std.testing;

pub fn sumWithArena(allocator: std.mem.Allocator, n: usize) !usize {
    var list: std.ArrayList(usize) = .empty;
    defer list.deinit(allocator);
    var i: usize = 1;
    while (i <= n) : (i += 1) {
        try list.append(allocator, i);
    }
    var total: usize = 0;
    for (list.items) |v| total += v;
    return total;
}

test "arena sum" {
    var arena = std.heap.ArenaAllocator.init(testing.allocator);
    defer arena.deinit();
    const a = arena.allocator();
    try testing.expectEqual(@as(usize, 6), try sumWithArena(a, 3));
}
