//! Lab 14-02 — Token bucket rate limit
//! WHY: Shape traffic so bursts are bounded and sustained rate is capped.
//! WORKED EXAMPLE: cap=2, rate=1/s — two allows, deny, refill after 1s.
//! HARD MODE: Multi-token take + wait-time estimate.

const std = @import("std");
const testing = std.testing;

pub const TokenBucket = struct {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last_ts: f64,

    pub fn init(capacity: f64, refill_per_sec: f64) TokenBucket {
        return .{
            .capacity = capacity,
            .refill_per_sec = refill_per_sec,
            .tokens = capacity,
            .last_ts = 0,
        };
    }

    fn refill(self: *TokenBucket, t: f64) void {
        if (t > self.last_ts) {
            self.tokens = @min(self.capacity, self.tokens + (t - self.last_ts) * self.refill_per_sec);
            self.last_ts = t;
        }
    }

    pub fn allow(self: *TokenBucket, t: f64) bool {
        return self.allowCost(t, 1.0);
    }

    pub fn allowCost(self: *TokenBucket, t: f64, cost: f64) bool {
        self.refill(t);
        if (self.tokens >= cost) {
            self.tokens -= cost;
            return true;
        }
        return false;
    }
};

test "burst then deny" {
    var b = TokenBucket.init(2.0, 1.0);
    try testing.expect(b.allow(0.0));
    try testing.expect(b.allow(0.0));
    try testing.expect(!b.allow(0.0));
}

test "refill over time" {
    var b = TokenBucket.init(2.0, 1.0);
    try testing.expect(b.allow(0.0));
    try testing.expect(b.allow(0.0));
    try testing.expect(!b.allow(0.0));
    try testing.expect(b.allow(1.0));
    try testing.expect(!b.allow(1.0));
    try testing.expect(b.allow(3.0));
}

test "custom cost" {
    var b = TokenBucket.init(5.0, 0.0);
    try testing.expect(b.allowCost(0.0, 3.0));
    try testing.expect(!b.allowCost(0.0, 3.0));
    try testing.expect(b.allowCost(0.0, 2.0));
}
