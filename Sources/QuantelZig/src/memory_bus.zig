const std = @import("std");

/// The Quantel unified memory bus.
/// All RAM, ROM, and VRAM are allocated once at startup.
/// After init(), the draw loop is guaranteed zero-allocation.
pub const MemoryBus = struct {
    allocator: std.mem.Allocator,
    ram: []u8,
    rom: []u8,
    vram: []u8,
    mmio_read: ?*const fn (u32, ?*anyopaque) callconv(.c) u32,
    mmio_write: ?*const fn (u32, u32, ?*anyopaque) callconv(.c) void,
    mmio_user_data: ?*anyopaque,
    rom_base: u32,
    rom_size: u32,

    pub fn init(allocator: std.mem.Allocator, ram_size: usize, rom_size: usize, vram_size: usize) !MemoryBus {
        const ram = try allocator.alloc(u8, ram_size);
        const rom = try allocator.alloc(u8, rom_size);
        const vram = try allocator.alloc(u8, vram_size);
        @memset(ram, 0);
        @memset(rom, 0);
        @memset(vram, 0);
        return MemoryBus{
            .allocator = allocator,
            .ram = ram,
            .rom = rom,
            .vram = vram,
            .mmio_read = null,
            .mmio_write = null,
            .mmio_user_data = null,
            .rom_base = 0,
            .rom_size = 0,
        };
    }

    pub fn deinit(self: *MemoryBus) void {
        self.allocator.free(self.ram);
        self.allocator.free(self.rom);
        self.allocator.free(self.vram);
    }

    pub fn loadRom(self: *MemoryBus, base: u32, data: []const u8) void {
        const len = @min(data.len, self.rom.len);
        @memcpy(self.rom[0..len], data[0..len]);
        self.rom_base = base;
        self.rom_size = @intCast(len);
    }

    pub fn read8(self: *MemoryBus, addr: u32) u8 {
        if (isMmio(addr)) {
            if (self.mmio_read) |cb| return @truncate(cb(addr, self.mmio_user_data));
        }
        if (addr >= self.rom_base and addr < self.rom_base + self.rom_size) {
            return self.rom[addr - self.rom_base];
        }
        if (addr < self.ram.len) return self.ram[addr];
        return 0;
    }

    pub fn read16(self: *MemoryBus, addr: u32) u16 {
        if (isMmio(addr)) {
            if (self.mmio_read) |cb| return @truncate(cb(addr, self.mmio_user_data));
        }
        const b0: u16 = self.read8(addr);
        const b1: u16 = self.read8(addr + 1);
        return (b0 << 8) | b1;
    }

    pub fn read32(self: *MemoryBus, addr: u32) u32 {
        const w0: u32 = self.read16(addr);
        const w1: u32 = self.read16(addr + 2);
        return (w0 << 16) | w1;
    }

    pub fn write8(self: *MemoryBus, addr: u32, val: u8) void {
        if (isMmio(addr)) {
            if (self.mmio_write) |cb| return cb(addr, val, self.mmio_user_data);
        }
        if (addr < self.ram.len) self.ram[addr] = val;
    }

    pub fn write16(self: *MemoryBus, addr: u32, val: u16) void {
        if (isMmio(addr)) {
            if (self.mmio_write) |cb| return cb(addr, val, self.mmio_user_data);
        }
        self.write8(addr, @truncate(val >> 8));
        self.write8(addr + 1, @truncate(val & 0xFF));
    }

    pub fn write32(self: *MemoryBus, addr: u32, val: u32) void {
        if (isMmio(addr)) {
            if (self.mmio_write) |cb| return cb(addr, val, self.mmio_user_data);
        }
        self.write16(addr, @truncate(val >> 16));
        self.write16(addr + 2, @truncate(val & 0xFFFF));
    }

    inline fn isMmio(addr: u32) bool {
        // Quantel graphics card MMIO region
        return addr >= 0xF00000 and addr <= 0xF00FFF;
    }
};
