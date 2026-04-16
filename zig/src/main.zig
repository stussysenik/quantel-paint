const std = @import("std");

/// The unified memory bus for the Quantel DPB-7001 simulation.
/// This struct holds the physical RAM and VRAM regions, allocated contiguously
/// to leverage Apple's Unified Memory Architecture when bridged to Metal.
pub const MemoryBus = struct {
    allocator: std.mem.Allocator,
    vram: []u8,
    ram: []u8,

    const VRAM_SIZE = 720 * 576 * 4; // 720x576, 32-bit pixels
    const RAM_SIZE = 2 * 1024 * 1024; // 2MB main RAM

    /// Initializes the memory bus, allocating a single contiguous block.
    pub fn init(allocator: std.mem.Allocator) !*MemoryBus {
        const bus = try allocator.create(MemoryBus);
        const total_size = VRAM_SIZE + RAM_SIZE;
        const memory_block = try allocator.alloc(u8, total_size);

        bus.* = .{
            .allocator = allocator,
            .vram = memory_block[0..VRAM_SIZE],
            .ram = memory_block[VRAM_SIZE..total_size],
        };

        // Zero-out memory to simulate a cold boot state.
        @memset(bus.vram, 0);
        @memset(bus.ram, 0);

        return bus;
    }

    /// Frees the memory used by the bus.
    pub fn deinit(bus: *MemoryBus) void {
        bus.allocator.free(bus.vram.ptr[0..(VRAM_SIZE + RAM_SIZE)]);
        bus.allocator.destroy(bus);
    }
};

// --- C-ABI Exports ---

/// Creates a new MemoryBus instance.
/// The returned pointer must be freed with `memory_bus_deinit`.
#[no_mangle]
pub export fn memory_bus_init() *MemoryBus {
    // We use the general purpose allocator for the bus itself.
    const bus = MemoryBus.init(std.heap.c_allocator) catch unreachable;
    return bus;
}

/// Frees the memory bus.
#[no_mangle]
pub export fn memory_bus_deinit(bus: *MemoryBus) void {
    bus.deinit();
}

/// Returns a pointer to the start of the VRAM.
#[no_mangle]
pub export fn memory_bus_get_vram(bus: *MemoryBus) [*c]u8 {
    return bus.vram.ptr;
}

/// Returns the size of the VRAM.
#[no_mangle]
pub export fn memory_bus_get_vram_size() usize {
    return MemoryBus.VRAM_SIZE;
}

test "init and deinit memory bus" {
    const allocator = std.testing.allocator;
    const bus = try MemoryBus.init(allocator);
    defer bus.deinit();

    try std.testing.expect(bus.vram.len == MemoryBus.VRAM_SIZE);
    try std.testing.expect(bus.ram.len == MemoryBus.RAM_SIZE);
}
