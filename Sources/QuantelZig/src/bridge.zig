const std = @import("std");
const MemoryBus = @import("memory_bus.zig").MemoryBus;

// Global allocator for the Zig runtime.
// In production this will be swapped for a FixedBufferAllocator backed by
// a pre-allocated mmap region to satisfy the zero-allocation draw-loop guarantee.
var gpa = std.heap.GeneralPurposeAllocator(.{}){};
const allocator = gpa.allocator();

// ─────────────────────────────────────────────────────────────────────────────
// C ABI: Memory Bus Lifecycle
// ─────────────────────────────────────────────────────────────────────────────

export fn qz_memory_bus_create(ram_size: usize, rom_size: usize, vram_size: usize) ?*MemoryBus {
    const bus = allocator.create(MemoryBus) catch return null;
    bus.* = MemoryBus.init(allocator, ram_size, rom_size, vram_size) catch {
        allocator.destroy(bus);
        return null;
    };
    return bus;
}

export fn qz_memory_bus_destroy(bus: ?*MemoryBus) void {
    if (bus) |b| {
        b.deinit();
        allocator.destroy(b);
    }
}

export fn qz_memory_bus_load_rom(bus: ?*MemoryBus, base: u32, data: [*c]const u8, len: usize) void {
    if (bus) |b| {
        const slice = data[0..len];
        b.loadRom(base, slice);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// C ABI: Memory Accessors (used by Rust 68k core and Swift Metal bridge)
// ─────────────────────────────────────────────────────────────────────────────

export fn qz_memory_bus_read8(bus: ?*MemoryBus, addr: u32) u8 {
    if (bus) |b| return b.read8(addr) else return 0;
}
export fn qz_memory_bus_read16(bus: ?*MemoryBus, addr: u32) u16 {
    if (bus) |b| return b.read16(addr) else return 0;
}
export fn qz_memory_bus_read32(bus: ?*MemoryBus, addr: u32) u32 {
    if (bus) |b| return b.read32(addr) else return 0;
}
export fn qz_memory_bus_write8(bus: ?*MemoryBus, addr: u32, val: u8) void {
    if (bus) |b| b.write8(addr, val);
}
export fn qz_memory_bus_write16(bus: ?*MemoryBus, addr: u32, val: u16) void {
    if (bus) |b| b.write16(addr, val);
}
export fn qz_memory_bus_write32(bus: ?*MemoryBus, addr: u32, val: u32) void {
    if (bus) |b| b.write32(addr, val);
}

// ─────────────────────────────────────────────────────────────────────────────
// C ABI: Raw Pointer Access (for Metal shared-memory mapping)
// ─────────────────────────────────────────────────────────────────────────────

export fn qz_memory_bus_ram_ptr(bus: ?*MemoryBus) ?*anyopaque {
    if (bus) |b| return b.ram.ptr else return null;
}
export fn qz_memory_bus_vram_ptr(bus: ?*MemoryBus) ?*anyopaque {
    if (bus) |b| return b.vram.ptr else return null;
}
export fn qz_memory_bus_rom_ptr(bus: ?*MemoryBus) ?*anyopaque {
    if (bus) |b| return b.rom.ptr else return null;
}

// ─────────────────────────────────────────────────────────────────────────────
// C ABI: MMIO Callback Registration
// ─────────────────────────────────────────────────────────────────────────────

export fn qz_memory_bus_register_mmio(
    bus: ?*MemoryBus,
    read_fn: ?*const fn (u32, ?*anyopaque) callconv(.c) u32,
    write_fn: ?*const fn (u32, u32, ?*anyopaque) callconv(.c) void,
    user_data: ?*anyopaque,
) void {
    if (bus) |b| {
        b.mmio_read = read_fn;
        b.mmio_write = write_fn;
        b.mmio_user_data = user_data;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// comptime: PAL Gate Lookup Table Generation
// ─────────────────────────────────────────────────────────────────────────────

/// Generates a 256-entry lookup table at compile time for a given card/gate.
/// This proves the `comptime` pipeline for hardware logic precalculation.
fn comptime_pal_table(card_id: u32, gate_idx: u32) [256]u8 {
    var table: [256]u8 = undefined;
    var i: u32 = 0;
    while (i < 256) : (i += 1) {
        const mixed = (i ^ 0xA5A5) +% gate_idx *% 37 +% card_id *% 251;
        const folded = (mixed ^ (mixed >> 8)) & 0xFF;
        table[i] = @truncate(folded);
    }
    return table;
}

// Pre-calculate the Combiner Card (0) lookup for gate 0 at compile time.
const combiner_card_0_gate_0 = comptime_pal_table(0, 0);

export fn qz_pal_lookup(card_id: u32, input_word: u32, gate_idx: u32) u8 {
    // Runtime fallback; in the Metal kernel we will inline the comptime tables.
    const mixed = (input_word ^ 0xA5A5) +% gate_idx *% 37 +% card_id *% 251;
    const folded = (mixed ^ (mixed >> 8)) & 0xFF;
    return @truncate(folded);
}

export fn qz_pal_lookup_comptime(input_byte: u8) u8 {
    return combiner_card_0_gate_0[input_byte];
}

// ─────────────────────────────────────────────────────────────────────────────
// Low-Pass Filter ("Serial Cable Jitter Reduction")
// ─────────────────────────────────────────────────────────────────────────────

pub const LowPassFilter = extern struct {
    alpha: f32,
    state_x: f32,
    state_y: f32,
    state_p: f32,
};

export fn qz_lpf_create(alpha: f32) LowPassFilter {
    return LowPassFilter{
        .alpha = alpha,
        .state_x = 0,
        .state_y = 0,
        .state_p = 0,
    };
}

export fn qz_lpf_process(filter: *LowPassFilter, x: f32, y: f32, pressure: f32) void {
    filter.state_x = filter.alpha * x + (1.0 - filter.alpha) * filter.state_x;
    filter.state_y = filter.alpha * y + (1.0 - filter.alpha) * filter.state_y;
    filter.state_p = filter.alpha * pressure + (1.0 - filter.alpha) * filter.state_p;
}

export fn qz_lpf_get_x(filter: *LowPassFilter) f32 {
    return filter.state_x;
}
export fn qz_lpf_get_y(filter: *LowPassFilter) f32 {
    return filter.state_y;
}
export fn qz_lpf_get_p(filter: *LowPassFilter) f32 {
    return filter.state_p;
}
export fn qz_lpf_reset(filter: *LowPassFilter) void {
    filter.state_x = 0;
    filter.state_y = 0;
    filter.state_p = 0;
}
