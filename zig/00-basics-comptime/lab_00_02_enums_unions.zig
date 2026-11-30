//! Lab 00-02 — Enums and tagged unions
//! WHY: Tagged unions replace null-soup and boolean pairs.
//! WORKED EXAMPLE: Token.number(3) / Token.ident("x"); describe.
//! HARD MODE: Exhaustive switch without else when possible.

const std = @import("std");
const testing = std.testing;

pub const Token = union(enum) {
    number: i64,
    ident: []const u8,
    plus,

    pub fn describe(self: Token) []const u8 {
        return switch (self) {
            .number => "number",
            .ident => "ident",
            .plus => "plus",
        };
    }
};

test "token describe" {
    try testing.expectEqualStrings("number", (Token{ .number = 3 }).describe());
    try testing.expectEqualStrings("ident", (Token{ .ident = "x" }).describe());
    try testing.expectEqualStrings("plus", (Token{ .plus = {} }).describe());
}
