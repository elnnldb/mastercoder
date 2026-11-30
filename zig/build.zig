const std = @import("std");

// Optional workspace-style runner: `zig build test` runs a smoke subset.
// Prefer `make test` / per-file `zig test` for the full curriculum.
pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    _ = target;
    _ = optimize;
    const unit = b.addTest(.{
        .root_source_file = b.path("00-basics-comptime/lab_00_01_comptime_fib.zig"),
    });
    const run_unit = b.addRunArtifact(unit);
    const test_step = b.step("test", "Run smoke zig tests (use make test for all)");
    test_step.dependOn(&run_unit.step);
}
