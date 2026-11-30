//! Lab 07-02 — Strategy pattern pricing
//! WHY: OCP via function pointers / strategies beats switch soup growth.
//! WORKED EXAMPLE: flat +50; percent 10%.
//! HARD MODE: Registry map name -> strategy.

const std = @import("std");
const testing = std.testing;

pub const PriceFn = *const fn (i32) i32;

pub fn flatFee(fee: i32) PriceFn {
    const S = struct {
        var f: i32 = 0;
        fn call(base: i32) i32 {
            return base + f;
        }
    };
    S.f = fee;
    return S.call;
}

pub fn priceWith(strategy: PriceFn, base: i32) i32 {
    return strategy(base);
}

pub fn percent10(base: i32) i32 {
    return base + @divTrunc(base * 10, 100);
}

test "pricing strategies" {
    // flatFee uses static for lab simplicity — fine for test
    const flat = flatFee(50);
    try testing.expectEqual(@as(i32, 150), priceWith(flat, 100));
    try testing.expectEqual(@as(i32, 110), priceWith(percent10, 100));
}
