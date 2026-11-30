//! Lab 08-01 — Builder for HttpRequest
//! WHY: Multi-field construction with required stages.
//! WORKED EXAMPLE: method+url required before build.
//! HARD MODE: Encode stages with distinct types.

const std = @import("std");
const testing = std.testing;

pub const HttpRequest = struct {
    method: []const u8,
    url: []const u8,
    body: []const u8 = "",
};

pub const Builder = struct {
    method: ?[]const u8 = null,
    url: ?[]const u8 = null,
    body: []const u8 = "",

    pub fn setMethod(self: *Builder, m: []const u8) *Builder {
        self.method = m;
        return self;
    }
    pub fn setUrl(self: *Builder, u: []const u8) *Builder {
        self.url = u;
        return self;
    }
    pub fn setBody(self: *Builder, b: []const u8) *Builder {
        self.body = b;
        return self;
    }
    pub fn build(self: Builder) !HttpRequest {
        return .{
            .method = self.method orelse return error.MissingMethod,
            .url = self.url orelse return error.MissingUrl,
            .body = self.body,
        };
    }
};

test "builder" {
    var b: Builder = .{};
    const req = try b.setMethod("GET").setUrl("/").build();
    try testing.expectEqualStrings("GET", req.method);
    try testing.expectError(error.MissingMethod, (Builder{}).build());
}
