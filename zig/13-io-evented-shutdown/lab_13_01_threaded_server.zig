//! Lab 13-01 — Threaded server sketch with stop flag
//! WHY: A server loop must observe shutdown without busy-spinning or leaking threads.
//! WORKED EXAMPLE: enqueue jobs 1..N, stop, workers exit after processing (or seeing stop).
//! HARD MODE: Add a max in-flight cap.
//!
//! Zig 0.17+: synchronization lives on `std.Io` (`Mutex` / `Condition`), not `std.Thread`.

const std = @import("std");
const testing = std.testing;

const CAP = 32;

const Server = struct {
    buf: [CAP]i32 = undefined,
    head: usize = 0,
    tail: usize = 0,
    count: usize = 0,
    stop: bool = false,
    sum: i64 = 0,
    io: std.Io,
    mutex: std.Io.Mutex = .init,
    not_empty: std.Io.Condition = .init,

    fn push(self: *Server, v: i32) bool {
        self.mutex.lockUncancelable(self.io);
        defer self.mutex.unlock(self.io);
        if (self.stop) return false;
        if (self.count == CAP) return false;
        self.buf[self.tail] = v;
        self.tail = (self.tail + 1) % CAP;
        self.count += 1;
        self.not_empty.signal(self.io);
        return true;
    }

    fn requestStop(self: *Server) void {
        self.mutex.lockUncancelable(self.io);
        defer self.mutex.unlock(self.io);
        self.stop = true;
        self.not_empty.broadcast(self.io);
    }

    fn workerLoop(self: *Server) void {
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
            self.sum += v;
            self.mutex.unlock(self.io);
        }
    }
};

fn workerEntry(s: *Server) void {
    s.workerLoop();
}

pub fn runServer(io: std.Io, n_workers: usize, items: []const i32) !i64 {
    var server = Server{ .io = io };
    const threads = try std.heap.page_allocator.alloc(std.Thread, n_workers);
    defer std.heap.page_allocator.free(threads);
    for (threads) |*t| {
        t.* = try std.Thread.spawn(.{}, workerEntry, .{&server});
    }
    for (items) |v| {
        if (!server.push(v)) return error.QueueFullOrStopped;
    }
    server.requestStop();
    for (threads) |t| t.join();
    return server.sum;
}

test "threaded server processes then stops" {
    const items = [_]i32{ 1, 2, 3, 4, 5, 6, 7, 8 };
    const sum = try runServer(testing.io, 2, &items);
    try testing.expectEqual(@as(i64, 36), sum);
}

test "reject after stop" {
    var server = Server{ .io = testing.io };
    server.requestStop();
    try testing.expect(!server.push(1));
}
