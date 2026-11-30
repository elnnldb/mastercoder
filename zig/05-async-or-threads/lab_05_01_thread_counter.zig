//! Lab 05-01 — Mutex-protected counter
//! WHY: Data races are UB — Mutex is the default shared mutable tool.
//! WORKED EXAMPLE: 4 threads × 1000 = 4000.
//! HARD MODE: Remove mutex; observe flaky wrong totals (don't ship).

const std = @import("std");
const testing = std.testing;

const Counter = struct {
    value: usize = 0,
    mutex: std.Thread.Mutex = .{},

    fn incr(self: *Counter) void {
        self.mutex.lock();
        defer self.mutex.unlock();
        self.value += 1;
    }
};

fn worker(c: *Counter, n: usize) void {
    var i: usize = 0;
    while (i < n) : (i += 1) c.incr();
}

pub fn hammer(threads: usize, per_thread: usize) !usize {
    var counter = Counter{};
    const handles = try std.heap.page_allocator.alloc(std.Thread, threads);
    defer std.heap.page_allocator.free(handles);
    for (handles) |*h| {
        h.* = try std.Thread.spawn(.{}, worker, .{ &counter, per_thread });
    }
    for (handles) |h| h.join();
    return counter.value;
}

test "thread counter" {
    try testing.expectEqual(@as(usize, 4000), try hammer(4, 1000));
}
