//! Lab 05-01 — Mutex-protected counter
//! WHY: Data races are UB — Mutex is the default shared mutable tool.
//! WORKED EXAMPLE: 4 threads × 1000 = 4000.
//! HARD MODE: Remove mutex; observe flaky wrong totals (don't ship).
//!
//! Zig 0.17+: `std.Io.Mutex` takes an `Io` (use `testing.io` in labs).

const std = @import("std");
const testing = std.testing;

const Counter = struct {
    value: usize = 0,
    io: std.Io,
    mutex: std.Io.Mutex = .init,

    fn incr(self: *Counter) void {
        self.mutex.lockUncancelable(self.io);
        defer self.mutex.unlock(self.io);
        self.value += 1;
    }
};

fn worker(c: *Counter, n: usize) void {
    var i: usize = 0;
    while (i < n) : (i += 1) c.incr();
}

pub fn hammer(io: std.Io, threads: usize, per_thread: usize) !usize {
    var counter = Counter{ .io = io };
    const handles = try std.heap.page_allocator.alloc(std.Thread, threads);
    defer std.heap.page_allocator.free(handles);
    for (handles) |*h| {
        h.* = try std.Thread.spawn(.{}, worker, .{ &counter, per_thread });
    }
    for (handles) |h| h.join();
    return counter.value;
}

test "thread counter" {
    try testing.expectEqual(@as(usize, 4000), try hammer(testing.io, 4, 1000));
}
