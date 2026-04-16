#pragma once

#include <cstdint>
#include <cstddef>

namespace quantel {

// Memory bus interface using C function pointers for Swift/C++ interop
using MemRead8Func  = uint8_t  (*)(uint32_t addr, void* userData);
using MemRead16Func = uint16_t (*)(uint32_t addr, void* userData);
using MemRead32Func = uint32_t (*)(uint32_t addr, void* userData);
using MemWrite8Func = void     (*)(uint32_t addr, uint8_t  val, void* userData);
using MemWrite16Func= void     (*)(uint32_t addr, uint16_t val, void* userData);
using MemWrite32Func= void     (*)(uint32_t addr, uint32_t val, void* userData);

struct MemBus {
    MemRead8Func  read8  = nullptr;
    void*         read8UserData  = nullptr;
    MemRead16Func read16 = nullptr;
    void*         read16UserData = nullptr;
    MemRead32Func read32 = nullptr;
    void*         read32UserData = nullptr;
    MemWrite8Func write8 = nullptr;
    void*         write8UserData = nullptr;
    MemWrite16Func write16= nullptr;
    void*         write16UserData= nullptr;
    MemWrite32Func write32= nullptr;
    void*         write32UserData= nullptr;
};

// Motorola 68000 architectural state
struct M68KState {
    uint32_t d[8];   // Data registers
    uint32_t a[8];   // Address registers (A7 = SSP/USP)
    uint32_t pc;     // Program counter
    uint16_t sr;     // Status register
    uint32_t cycles; // Total cycles executed
    bool stopped;
    bool trace;
};

// Thin C++ wrapper around the Rust m68k core
class Cpu68k {
public:
    Cpu68k();
    
    void reset(uint32_t pc);
    
    // Execute up to `maxCycles` cycles; returns actual cycles consumed
    uint32_t step(uint32_t maxCycles);
    
    void attachBus(const MemBus& bus);
    
    M68KState state() const;
    
private:
    void* m_rustCpu = nullptr;
    MemBus m_bus;
    
    static uint8_t  busRead8 (void* bus, uint32_t addr);
    static uint16_t busRead16(void* bus, uint32_t addr);
    static uint32_t busRead32(void* bus, uint32_t addr);
    static void     busWrite8 (void* bus, uint32_t addr, uint8_t  val);
    static void     busWrite16(void* bus, uint32_t addr, uint16_t val);
    static void     busWrite32(void* bus, uint32_t addr, uint32_t val);
};

} // namespace quantel
