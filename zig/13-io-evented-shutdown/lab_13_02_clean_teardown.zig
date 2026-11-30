//! Lab 13-02 — Clean teardown / drain
//! WHY: requestStop alone is not enough — wait until in-flight work finishes before join.
//! WORKED EXAMPLE: drainWait returns only when queue empty and active==0.
//! HARD MODE: Drop-on-stop mode that closes fds without processing.
//!
//! Zig 0.17+: use `std.Io.Mutex` / `Condition` with an `Io` handle (`testing.io` in labs).

const std = @import("std");
const testing = std.testing;

const CAP = 8;

const Pool = struct {
    buf: [CAP]i32 = undefined,
    head: usize = 0,
    tail: usize = 0,
    count: usize = 0,
    stop: bool = false,
    active: usize = 0,
    sum: i64 = 0,
    io: std.Io,
    mutex: std.Io.Mutex = .init,
    not_empty: std.Io.Condition = .init,
    not_full: std.Io.Condition = .init,
    drained: std.Io.Condition = .init,

    /// Blocks while full until space appears, or returns false if stopped.
    fn submit(self: *Pool, v: i32) bool {
        self.mutex.lockUncancelable(self.io);
        defer self.mutex.unlock(self.io);
        while (self.count == CAP and !self.stop) {
            self.not_full.waitUncancelable(self.io, &self.mutex);
        }
        if (self.stop) return false;
        self.buf[self.tail] = v;
        self.tail = (self.tail + 1) % CAP;
        self.count += 1;
        self.not_empty.signal(self.io);
        return true;
    }

    fn requestStop(self: *Pool) void {
        self.mutex.lockUncancelable(self.io);
        defer self.mutex.unlock(self.io);
        self.stop = true;
        self.not_empty.broadcast(self.io);
        self.not_full.broadcast(self.io);
    }

    fn waitDrained(self: *Pool) void {
        self.mutex.lockUncancelable(self.io);
        defer self.mutex.unlock(self.io);
        while (self.count > 0 or self.active > 0) {
            self.drained.waitUncancelable(self.io, &self.mutex);
        }
    }

    fn workerLoop(self: *Pool) void {
        while (true) {
            self.mutex.lockUncancelable(self.io);
            while (self.count == 0 and !self.stop) {
                self.not_empty.waitUncancelable(self.io, &self.mutex);
            }
            if (self.count == 0 and self.stop) {
                self.mutex.unlock(self.io);
                return;
            }
            const v = self.buf[self.head];
            self.head = (self.head + 1) % CAP;
            self.count -= 1;
            self.active += 1;
            self.not_full.signal(self.io);
            self.mutex.unlock(self.io);

            self.mutex.lockUncancelable(self.io);
            self.sum += v;
            self.active -= 1;
            if (self.count == 0 and self.active == 0) {
                self.drained.broadcast(self.io);
            }
            self.mutex.unlock(self.io);
        }
    }
};

fn workerEntry(p: *Pool) void {
    p.workerLoop();
}

pub fn drainSum(io: std.Io, n_workers: usize, n_items: i32) !i64 {
    var pool = Pool{ .io = io };
    const threads = try std.heap.page_allocator.alloc(std.Thread, n_workers);
    defer std.heap.page_allocator.free(threads);
    for (threads) |*t| {
        t.* = try std.Thread.spawn(.{}, workerEntry, .{&pool});
    }
    var i: i32 = 1;
    while (i <= n_items) : (i += 1) {
        if (!pool.submit(i)) return error.SubmitFailed;
    }
    pool.requestStop();
    if (pool.submit(999)) return error.ShouldRejectAfterStop;
    pool.waitDrained();
    for (threads) |t| t.join();
    return pool.sum;
}

test "drain completes all work" {
    const n: i32 = 30;
    const sum = try drainSum(testing.io, 3, n);
    const expected: i64 = @divTrunc(@as(i64, n) * (@as(i64, n) + 1), 2);
    try testing.expectEqual(expected, sum);
}

test "reject after stop" {
    var pool = Pool{ .io = testing.io };
    pool.requestStop();
    try testing.expect(!pool.submit(1));
}
