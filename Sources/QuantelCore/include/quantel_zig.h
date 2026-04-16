#pragma once

#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

// ═════════════════════════════════════════════════════════════════════════════
// Zig Memory Bus
// ═════════════════════════════════════════════════════════════════════════════

typedef struct MemoryBus MemoryBus;

MemoryBus* qz_memory_bus_create(size_t ram_size, size_t rom_size, size_t vram_size);
void       qz_memory_bus_destroy(MemoryBus* bus);
void       qz_memory_bus_load_rom(MemoryBus* bus, uint32_t base, const uint8_t* data, size_t len);

uint8_t  qz_memory_bus_read8 (MemoryBus* bus, uint32_t addr);
uint16_t qz_memory_bus_read16(MemoryBus* bus, uint32_t addr);
uint32_t qz_memory_bus_read32(MemoryBus* bus, uint32_t addr);
void     qz_memory_bus_write8 (MemoryBus* bus, uint32_t addr, uint8_t  val);
void     qz_memory_bus_write16(MemoryBus* bus, uint32_t addr, uint16_t val);
void     qz_memory_bus_write32(MemoryBus* bus, uint32_t addr, uint32_t val);

void* qz_memory_bus_ram_ptr (MemoryBus* bus);
void* qz_memory_bus_vram_ptr(MemoryBus* bus);
void* qz_memory_bus_rom_ptr (MemoryBus* bus);

typedef uint32_t (*QzMmioReadFn) (uint32_t addr, void* user_data);
typedef void     (*QzMmioWriteFn)(uint32_t addr, uint32_t val, void* user_data);

void qz_memory_bus_register_mmio(
    MemoryBus* bus,
    QzMmioReadFn read_fn,
    QzMmioWriteFn write_fn,
    void* user_data
);

// ═════════════════════════════════════════════════════════════════════════════
// Zig PAL / Logic Helpers
// ═════════════════════════════════════════════════════════════════════════════

uint8_t qz_pal_lookup(uint32_t card_id, uint32_t input_word, uint32_t gate_idx);
uint8_t qz_pal_lookup_comptime(uint8_t input_byte);

// ═════════════════════════════════════════════════════════════════════════════
// Zig Low-Pass Filter (Serial Cable Jitter Reduction)
// ═════════════════════════════════════════════════════════════════════════════

typedef struct {
    float alpha;
    float state_x;
    float state_y;
    float state_p;
} QzLowPassFilter;

QzLowPassFilter qz_lpf_create(float alpha);
void            qz_lpf_process(QzLowPassFilter* filter, float x, float y, float pressure);
float           qz_lpf_get_x(QzLowPassFilter* filter);
float           qz_lpf_get_y(QzLowPassFilter* filter);
float           qz_lpf_get_p(QzLowPassFilter* filter);
void            qz_lpf_reset(QzLowPassFilter* filter);

// ═════════════════════════════════════════════════════════════════════════════
// Rust Ring Buffer & Quantization
// ═════════════════════════════════════════════════════════════════════════════

typedef struct TabletQueue TabletQueue;

TabletQueue* qr_ring_buffer_create(uint32_t capacity);
void         qr_ring_buffer_destroy(TabletQueue* queue);
int32_t      qr_ring_buffer_push(TabletQueue* queue, uint16_t x, uint16_t y, uint16_t pressure, uint16_t flags);
int32_t      qr_ring_buffer_pop(TabletQueue* queue, uint16_t* out_x, uint16_t* out_y, uint16_t* out_pressure, uint16_t* out_flags);
uint16_t     qr_quantize_pressure(uint16_t pressure_in, uint16_t max_in, uint8_t bit_depth);

#ifdef __cplusplus
}
#endif
