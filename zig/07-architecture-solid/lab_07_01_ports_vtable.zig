//! Lab 07-01 — VTable port / DIP
//! WHY: Domain should depend on interfaces (vtable), not concrete IO.
//! WORKED EXAMPLE: Transfer via Ledger vtable on in-memory balances.
//! HARD MODE: Add failing ledger; domain unchanged.

const std = @import("std");
const testing = std.testing;

pub const Ledger = struct {
    ptr: *anyopaque,
    getBalanceFn: *const fn (*anyopaque, u8) i32,
    applyFn: *const fn (*anyopaque, u8, i32) anyerror!i32,

    pub fn getBalance(self: Ledger, account: u8) i32 {
        return self.getBalanceFn(self.ptr, account);
    }
    pub fn apply(self: Ledger, account: u8, delta: i32) !i32 {
        return self.applyFn(self.ptr, account, delta);
    }
};

const MemLedger = struct {
    bals: [4]i32 = .{ 0, 0, 0, 0 },

    fn get(ptr: *anyopaque, account: u8) i32 {
        const self: *MemLedger = @ptrCast(@alignCast(ptr));
        return self.bals[account];
    }
    fn apply(ptr: *anyopaque, account: u8, delta: i32) anyerror!i32 {
        const self: *MemLedger = @ptrCast(@alignCast(ptr));
        const next = self.bals[account] + delta;
        if (next < 0) return error.Insufficient;
        self.bals[account] = next;
        return next;
    }
    fn port(self: *MemLedger) Ledger {
        return .{ .ptr = self, .getBalanceFn = get, .applyFn = apply };
    }
};

pub fn transfer(ledger: Ledger, src: u8, dst: u8, amount: i32) !void {
    if (amount <= 0) return error.BadAmount;
    _ = try ledger.apply(src, -amount);
    _ = try ledger.apply(dst, amount);
}

test "ports transfer" {
    var mem = MemLedger{ .bals = .{ 100, 0, 0, 0 } };
    const ledger = mem.port();
    try transfer(ledger, 0, 1, 40);
    try testing.expectEqual(@as(i32, 60), ledger.getBalance(0));
    try testing.expectEqual(@as(i32, 40), ledger.getBalance(1));
}
