//! Lab 14-01 — Circuit breaker
//! WHY: Fail-fast when a dependency is down beats amplifying the outage.
//! WORKED EXAMPLE: threshold 2 opens; after cooldown, half-open success closes.
//! HARD MODE: Separate consecutive vs total failure windows.

const std = @import("std");
const testing = std.testing;

pub const State = enum { closed, open, half_open };

pub const CircuitBreaker = struct {
    failure_threshold: u32,
    cooldown_ticks: i32,
    state: State = .closed,
    failures: u32 = 0,
    opened_at: i32 = -1,
    now: i32 = 0,

    pub fn tick(self: *CircuitBreaker, n: i32) void {
        self.now += n;
    }

    pub fn allow(self: *CircuitBreaker) bool {
        if (self.state == .open) {
            if (self.now - self.opened_at >= self.cooldown_ticks) {
                self.state = .half_open;
                return true;
            }
            return false;
        }
        return true;
    }

    pub fn onSuccess(self: *CircuitBreaker) void {
        self.failures = 0;
        self.state = .closed;
    }

    pub fn onFailure(self: *CircuitBreaker) void {
        self.failures += 1;
        if (self.state == .half_open or self.failures >= self.failure_threshold) {
            self.state = .open;
            self.opened_at = self.now;
            self.failures = 0;
        }
    }
};

test "trips open" {
    var b = CircuitBreaker{ .failure_threshold = 2, .cooldown_ticks = 5 };
    try testing.expect(b.allow());
    b.onFailure();
    try testing.expect(b.state == .closed);
    b.onFailure();
    try testing.expect(b.state == .open);
    try testing.expect(!b.allow());
}

test "half open then close" {
    var b = CircuitBreaker{ .failure_threshold = 2, .cooldown_ticks = 3 };
    b.onFailure();
    b.onFailure();
    b.tick(3);
    try testing.expect(b.allow());
    try testing.expect(b.state == .half_open);
    b.onSuccess();
    try testing.expect(b.state == .closed);
}

test "half open failure reopens" {
    var b = CircuitBreaker{ .failure_threshold = 1, .cooldown_ticks = 2 };
    b.onFailure();
    b.tick(2);
    try testing.expect(b.allow());
    b.onFailure();
    try testing.expect(b.state == .open);
    try testing.expect(!b.allow());
}
