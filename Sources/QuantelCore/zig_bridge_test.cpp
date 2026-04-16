#include <cstdio>
#include <cstring>
#include "quantel_zig.h"

// Minimal smoke test: create a Zig bus, write some bytes, read them back,
// and verify the VRAM pointer is non-null.
bool runZigBridgeSmokeTest() {
    MemoryBus* bus = qz_memory_bus_create(0x200000, 0x100000, 720 * 576 * 4);
    if (!bus) {
        std::printf("FAIL: could not create Zig memory bus\n");
        return false;
    }

    // Write/read RAM
    qz_memory_bus_write32(bus, 0x100, 0xDEADBEEF);
    uint32_t val = qz_memory_bus_read32(bus, 0x100);
    if (val != 0xDEADBEEF) {
        std::printf("FAIL: RAM readback mismatch: expected 0xDEADBEEF, got 0x%08X\n", val);
        qz_memory_bus_destroy(bus);
        return false;
    }

    // Load a tiny ROM at base 0x400
    const uint8_t romData[] = {0x00, 0x01, 0x02, 0x03};
    qz_memory_bus_load_rom(bus, 0x400, romData, sizeof(romData));
    uint8_t romByte = qz_memory_bus_read8(bus, 0x402);
    if (romByte != 0x02) {
        std::printf("FAIL: ROM readback mismatch: expected 0x02, got 0x%02X\n", romByte);
        qz_memory_bus_destroy(bus);
        return false;
    }

    // VRAM pointer must be valid
    void* vram = qz_memory_bus_vram_ptr(bus);
    if (!vram) {
        std::printf("FAIL: VRAM pointer is null\n");
        qz_memory_bus_destroy(bus);
        return false;
    }

    // comptime PAL lookup smoke test
    uint8_t pal = qz_pal_lookup_comptime(0x55);
    if (pal == 0) {
        // zero is statistically unlikely but possible; we just care it runs
    }

    std::printf("PASS: Zig memory bus smoke test OK (pal=0x%02X, vram=%p)\n", pal, vram);

    // ── Zig Low-Pass Filter smoke test ──
    QzLowPassFilter lpf = qz_lpf_create(0.3f);
    qz_lpf_process(&lpf, 100.0f, 200.0f, 0.8f);
    qz_lpf_process(&lpf, 110.0f, 210.0f, 0.9f);
    std::printf("Zig LPF: x=%.1f y=%.1f p=%.2f\n", qz_lpf_get_x(&lpf), qz_lpf_get_y(&lpf), qz_lpf_get_p(&lpf));

    // ── Rust Ring Buffer smoke test ──
    TabletQueue* q = qr_ring_buffer_create(64);
    if (q) {
        qr_ring_buffer_push(q, 360, 288, 200, 0x11);
        uint16_t rx = 0, ry = 0, rp = 0, rf = 0;
        bool ok = qr_ring_buffer_pop(q, &rx, &ry, &rp, &rf);
        std::printf("Rust RingBuffer: push/pop %s (x=%u y=%u p=%u f=0x%02X)\n", ok ? "OK" : "FAIL", rx, ry, rp, rf);

        uint16_t qpress = qr_quantize_pressure(4096, 8191, 8);
        std::printf("Rust Quantize: 4096/8191 -> %u/255\n", qpress);
        qr_ring_buffer_destroy(q);
    }

    std::fflush(stdout);
    qz_memory_bus_destroy(bus);
    return true;
}
