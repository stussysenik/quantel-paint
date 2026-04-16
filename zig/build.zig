const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});

    const lib = b.addStaticLibrary("quantel_bus", "src/main.zig");
    lib.setTarget(target);
    lib.setBuildMode(optimize);
    lib.install();
    
    const main_tests = b.addTest("src/main.zig");
    main_tests.setTarget(target);
    main_tests.setBuildMode(optimize);

    const test_step = b.step("test", "Run library tests");
    test_step.dependOn(&main_tests.step);
}
