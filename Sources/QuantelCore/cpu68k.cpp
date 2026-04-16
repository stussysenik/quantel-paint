#include "cpu68k.hpp"
#include "quantel_rust.h"

namespace quantel {

// ── Lifecycle ───────────────────────────────────────────────────────────────

Cpu68k::Cpu68k() {
    m_rustCpu = qr_cpu_create();
}

void Cpu68k::reset(uint32_t pc) {
    if (m_rustCpu) {
        qr_cpu_reset(static_cast<::Cpu68K*>(m_rustCpu), pc);
    }
}

uint32_t Cpu68k::step(uint32_t maxCycles) {
    if (!m_rustCpu) return 0;
    return qr_cpu_step(static_cast<::Cpu68K*>(m_rustCpu), maxCycles);
}

void Cpu68k::attachBus(const MemBus& bus) {
    m_bus = bus;
    if (m_rustCpu) {
        qr_cpu_attach_bus(
            static_cast<::Cpu68K*>(m_rustCpu),
            this,
            busRead8,
            busRead16,
            busRead32,
            busWrite8,
            busWrite16,
            busWrite32
        );
    }
}

M68KState Cpu68k::state() const {
    M68KState st{};
    if (!m_rustCpu) return st;
    
    ::M68KState rustSt;
    qr_cpu_get_state(static_cast<::Cpu68K*>(m_rustCpu), &rustSt);
    
    for (int i = 0; i < 8; ++i) {
        st.d[i] = rustSt.d[i];
        st.a[i] = rustSt.a[i];
    }
    st.pc = rustSt.pc;
    st.sr = rustSt.sr;
    st.stopped = rustSt.stopped != 0;
    st.trace = false; // not exposed separately in Rust struct yet
    return st;
}

// ── Static bus adapters ─────────────────────────────────────────────────────

uint8_t Cpu68k::busRead8(void* bus, uint32_t addr) {
    auto* self = static_cast<Cpu68k*>(bus);
    if (self->m_bus.read8) {
        return self->m_bus.read8(addr, self->m_bus.read8UserData);
    }
    return 0;
}

uint16_t Cpu68k::busRead16(void* bus, uint32_t addr) {
    auto* self = static_cast<Cpu68k*>(bus);
    if (self->m_bus.read16) {
        return self->m_bus.read16(addr, self->m_bus.read16UserData);
    }
    return 0;
}

uint32_t Cpu68k::busRead32(void* bus, uint32_t addr) {
    auto* self = static_cast<Cpu68k*>(bus);
    if (self->m_bus.read32) {
        return self->m_bus.read32(addr, self->m_bus.read32UserData);
    }
    return 0;
}

void Cpu68k::busWrite8(void* bus, uint32_t addr, uint8_t val) {
    auto* self = static_cast<Cpu68k*>(bus);
    if (self->m_bus.write8) {
        self->m_bus.write8(addr, val, self->m_bus.write8UserData);
    }
}

void Cpu68k::busWrite16(void* bus, uint32_t addr, uint16_t val) {
    auto* self = static_cast<Cpu68k*>(bus);
    if (self->m_bus.write16) {
        self->m_bus.write16(addr, val, self->m_bus.write16UserData);
    }
}

void Cpu68k::busWrite32(void* bus, uint32_t addr, uint32_t val) {
    auto* self = static_cast<Cpu68k*>(bus);
    if (self->m_bus.write32) {
        self->m_bus.write32(addr, val, self->m_bus.write32UserData);
    }
}

} // namespace quantel
