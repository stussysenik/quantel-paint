#pragma once
#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

// ═════════════════════════════════════════════════════════════════════════════
// Rust 68k CPU Core
// ═════════════════════════════════════════════════════════════════════════════

typedef struct Cpu68K Cpu68K;

typedef struct {
    uint32_t d[8];
    uint32_t a[8];
    uint32_t pc;
    uint16_t sr;
    uint32_t ssp;
    uint32_t usp;
    uint8_t  halted;
    uint8_t  stopped;
} M68KState;

Cpu68K* qr_cpu_create(void);
void    qr_cpu_destroy(Cpu68K* cpu);
void    qr_cpu_reset(Cpu68K* cpu, uint32_t pc);
void    qr_cpu_attach_bus(
            Cpu68K* cpu,
            void* bus,
            uint8_t  (*read8 )(void* bus, uint32_t addr),
            uint16_t (*read16)(void* bus, uint32_t addr),
            uint32_t (*read32)(void* bus, uint32_t addr),
            void (*write8 )(void* bus, uint32_t addr, uint8_t  val),
            void (*write16)(void* bus, uint32_t addr, uint16_t val),
            void (*write32)(void* bus, uint32_t addr, uint32_t val)
        );
uint32_t qr_cpu_step(Cpu68K* cpu, uint32_t max_cycles);
void     qr_cpu_get_state(Cpu68K* cpu, M68KState* out_state);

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
