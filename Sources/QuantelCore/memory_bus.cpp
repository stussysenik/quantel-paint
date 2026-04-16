#include "memory_bus.hpp"
#include <cstring>

namespace quantel {

MemoryBus::MemoryBus(size_t ramSize) : m_ram(ramSize, 0) {}

void MemoryBus::loadROM(uint32_t baseAddr, const std::vector<uint8_t>& data) {
    m_rom = data;
    m_romBase = baseAddr;
    m_romMask = static_cast<uint32_t>(data.size()) - 1;
}

void MemoryBus::registerMMIO(uint32_t start, uint32_t end,
                             MMIOReadFunc r, MMIOWriteFunc w, void* userData) {
    m_mmioRegions.push_back({start, end, r, w, userData});
}

const MemoryBus::MMIORegion* MemoryBus::findMMIO(uint32_t addr) const {
    for (const auto& region : m_mmioRegions) {
        if (addr >= region.start && addr <= region.end) {
            return &region;
        }
    }
    return nullptr;
}

MemoryBus::MMIORegion* MemoryBus::findMMIO(uint32_t addr) {
    for (auto& region : m_mmioRegions) {
        if (addr >= region.start && addr <= region.end) {
            return &region;
        }
    }
    return nullptr;
}

uint8_t MemoryBus::read8(uint32_t addr) const {
    if (auto* region = findMMIO(addr)) {
        return static_cast<uint8_t>(region->read(addr, region->userData));
    }
    if (addr >= m_romBase && addr < m_romBase + m_rom.size()) {
        return m_rom[addr - m_romBase];
    }
    if (addr < m_ram.size()) {
        return m_ram[addr];
    }
    return 0;
}

uint16_t MemoryBus::read16(uint32_t addr) const {
    if (auto* region = findMMIO(addr)) {
        return static_cast<uint16_t>(region->read(addr, region->userData));
    }
    if (addr >= m_romBase && addr + 1 < m_romBase + m_rom.size()) {
        return (m_rom[addr - m_romBase] << 8) | m_rom[addr - m_romBase + 1];
    }
    if (addr + 1 < m_ram.size()) {
        return (m_ram[addr] << 8) | m_ram[addr + 1];
    }
    return 0;
}

uint32_t MemoryBus::read32(uint32_t addr) const {
    return (static_cast<uint32_t>(read16(addr)) << 16) | read16(addr + 2);
}

void MemoryBus::write8(uint32_t addr, uint8_t val) {
    if (auto* region = findMMIO(addr)) {
        region->write(addr, val, region->userData);
        return;
    }
    if (addr < m_ram.size()) {
        m_ram[addr] = val;
    }
}

void MemoryBus::write16(uint32_t addr, uint16_t val) {
    if (auto* region = findMMIO(addr)) {
        region->write(addr, val, region->userData);
        return;
    }
    if (addr + 1 < m_ram.size()) {
        m_ram[addr] = val >> 8;
        m_ram[addr + 1] = val & 0xFF;
    }
}

void MemoryBus::write32(uint32_t addr, uint32_t val) {
    if (auto* region = findMMIO(addr)) {
        region->write(addr, val, region->userData);
        return;
    }
    write16(addr, val >> 16);
    write16(addr + 2, val & 0xFFFF);
}

} // namespace quantel
