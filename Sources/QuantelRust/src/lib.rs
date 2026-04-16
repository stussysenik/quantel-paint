/// C ABI surface for the Rust 68k core, ring buffer, and serialization engine.

pub mod m68k;
pub mod ring_buffer;
pub mod quantize;

use m68k::{M68K, M68KState, CpuBus};
use ring_buffer::TabletRingBuffer;
use std::ffi::c_void;

// ═════════════════════════════════════════════════════════════════════════════
// Rust 68k CPU Core C ABI
// ═════════════════════════════════════════════════════════════════════════════

/// Opaque handle to the Rust 68k CPU.
pub struct Cpu68K {
    cpu: M68K,
}

#[no_mangle]
pub extern "C" fn qr_cpu_create() -> *mut Cpu68K {
    let cpu = Box::new(Cpu68K { cpu: M68K::new() });
    Box::into_raw(cpu)
}

#[no_mangle]
pub unsafe extern "C" fn qr_cpu_destroy(cpu: *mut Cpu68K) {
    if !cpu.is_null() {
        let _ = Box::from_raw(cpu);
    }
}

#[no_mangle]
pub unsafe extern "C" fn qr_cpu_reset(cpu: *mut Cpu68K, pc: u32) {
    if !cpu.is_null() {
        (*cpu).cpu.reset(pc);
    }
}

#[no_mangle]
pub unsafe extern "C" fn qr_cpu_attach_bus(
    cpu: *mut Cpu68K,
    bus: *mut c_void,
    read8: unsafe extern "C" fn(*mut c_void, u32) -> u8,
    read16: unsafe extern "C" fn(*mut c_void, u32) -> u16,
    read32: unsafe extern "C" fn(*mut c_void, u32) -> u32,
    write8: unsafe extern "C" fn(*mut c_void, u32, u8),
    write16: unsafe extern "C" fn(*mut c_void, u32, u16),
    write32: unsafe extern "C" fn(*mut c_void, u32, u32),
) {
    if !cpu.is_null() {
        (*cpu).cpu.attach_bus(CpuBus {
            bus,
            read8,
            read16,
            read32,
            write8,
            write16,
            write32,
        });
    }
}

#[no_mangle]
pub unsafe extern "C" fn qr_cpu_step(cpu: *mut Cpu68K, max_cycles: u32) -> u32 {
    if cpu.is_null() {
        return 0;
    }
    (*cpu).cpu.step(max_cycles)
}

#[no_mangle]
pub unsafe extern "C" fn qr_cpu_get_state(cpu: *mut Cpu68K, out_state: *mut M68KState) {
    if cpu.is_null() || out_state.is_null() {
        return;
    }
    *out_state = (*cpu).cpu.state;
}

// ═════════════════════════════════════════════════════════════════════════════
// Rust Ring Buffer & Quantization
// ═════════════════════════════════════════════════════════════════════════════

/// Opaque handle to the tablet ring buffer.
pub struct TabletQueue {
    buffer: TabletRingBuffer,
}

#[no_mangle]
pub extern "C" fn qr_ring_buffer_create(capacity: u32) -> *mut TabletQueue {
    let queue = Box::new(TabletQueue {
        buffer: TabletRingBuffer::new(capacity as usize),
    });
    Box::into_raw(queue)
}

#[no_mangle]
pub unsafe extern "C" fn qr_ring_buffer_destroy(queue: *mut TabletQueue) {
    if !queue.is_null() {
        let _ = Box::from_raw(queue);
    }
}

/// Pushes a tablet event into the ring buffer. Returns 1 on success, 0 if full.
#[no_mangle]
pub unsafe extern "C" fn qr_ring_buffer_push(
    queue: *mut TabletQueue,
    x: u16,
    y: u16,
    pressure: u16,
    flags: u16,
) -> i32 {
    if queue.is_null() {
        return 0;
    }
    let q = &mut (*queue).buffer;
    let word = ((flags as u64) << 48)
        | ((pressure as u64) << 32)
        | ((y as u64) << 16)
        | (x as u64);
    if q.push(word) {
        1
    } else {
        0
    }
}

/// Pops a tablet event from the ring buffer. Returns 1 on success, 0 if empty.
#[no_mangle]
pub unsafe extern "C" fn qr_ring_buffer_pop(
    queue: *mut TabletQueue,
    out_x: *mut u16,
    out_y: *mut u16,
    out_pressure: *mut u16,
    out_flags: *mut u16,
) -> i32 {
    if queue.is_null() || out_x.is_null() || out_y.is_null() || out_pressure.is_null() || out_flags.is_null() {
        return 0;
    }
    let q = &mut (*queue).buffer;
    if let Some(word) = q.pop() {
        *out_x = (word & 0xFFFF) as u16;
        *out_y = ((word >> 16) & 0xFFFF) as u16;
        *out_pressure = ((word >> 32) & 0xFFFF) as u16;
        *out_flags = ((word >> 48) & 0xFFFF) as u16;
        1
    } else {
        0
    }
}

/// Quantizes Wacom pressure (0..8191) to the Quantel ADC bit-depth (default 8-bit).
#[no_mangle]
pub extern "C" fn qr_quantize_pressure(pressure_in: u16, max_in: u16, bit_depth: u8) -> u16 {
    let max_out = ((1u32 << bit_depth) - 1) as f32;
    let normalized = (pressure_in as f32) / (max_in as f32);
    let _linear = (normalized * max_out).floor() as u16;
    // Apply a log gamma to mimic the original spring-loaded stylus feel.
    let gamma = 1.8f32;
    let log_val = (normalized.powf(gamma) * max_out).floor() as u16;
    log_val.min(max_out as u16)
}
