//! Lab 12-02 — Semver bump
//! WHY: Publish hygiene — bump correctly or break ecosystems.
//! WORKED EXAMPLE: 1.2.3 minor -> 1.3.0
//! HARD MODE: Pre-release tags.

const std = @import("std");
const testing = std.testing;

pub const Version = struct {
    major: u32,
    minor: u32,
    patch: u32,

    pub fn bumpMinor(self: Version) Version {
        return .{ .major = self.major, .minor = self.minor + 1, .patch = 0 };
    }

    pub fn format(self: Version, buf: []u8) ![]u8 {
        return std.fmt.bufPrint(buf, "{d}.{d}.{d}", .{ self.major, self.minor, self.patch });
    }
};

test "semver" {
    const v = (Version{ .major = 1, .minor = 2, .patch = 3 }).bumpMinor();
    var buf: [16]u8 = undefined;
    try testing.expectEqualStrings("1.3.0", try v.format(&buf));
}
