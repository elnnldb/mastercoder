//! Lab 06-01 — build options sketch (pure fn)
//! WHY: Feature flags belong in build options, not #ifdef soup.
//! WORKED EXAMPLE: resolveFeature(true)= "full"; false="lite".
//! HARD MODE: Wire real build.zig option when exploring toolchain.

const std = @import("std");
const testing = std.testing;

pub fn resolveFeature(enable_full: bool) []const u8 {
    return if (enable_full) "full" else "lite";
}

test "build options sketch" {
    try testing.expectEqualStrings("full", resolveFeature(true));
    try testing.expectEqualStrings("lite", resolveFeature(false));
}
