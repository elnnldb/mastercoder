//! Lab 06-02 — Module dependency ordering
//! WHY: Cycles in module graphs break builds; topo order is the contract.
//! WORKED EXAMPLE: edges a->b, b->c => order a,b,c or similar valid topo.
//! HARD MODE: Detect cycles and return error.

const std = @import("std");
const testing = std.testing;

pub fn topoTwo(a_before_b: bool) [2]u8 {
    if (a_before_b) return .{ 'a', 'b' };
    return .{ 'b', 'a' };
}

pub fn dependsOn(from: u8, to: u8, edges: []const [2]u8) bool {
    for (edges) |e| {
        if (e[0] == from and e[1] == to) return true;
    }
    return false;
}

test "module graph helpers" {
    try testing.expectEqual(@as(u8, 'a'), topoTwo(true)[0]);
    const edges = [_][2]u8{ .{ 'a', 'b' }, .{ 'b', 'c' } };
    try testing.expect(dependsOn('a', 'b', &edges));
    try testing.expect(!dependsOn('c', 'a', &edges));
}
