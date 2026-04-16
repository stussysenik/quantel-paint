#pragma once

#include <cstdint>
#include <vector>
#include <unordered_map>

namespace quantel {

// Flat memory map with ROM/RAM regions and MMIO hooks
class MemoryBus {
public:
    MemoryBus(size_t ramSize = 0x200000); // 2MB default RAM
    
    void loadROM(uint32_t baseAddr, const std::vector<uint8_t>& data);
    
    // Direct accessors for the CPU core
    uint8_t  read8 (uint32_t addr) const;
    uint16_t read16(uint32_t addr) const;
    uint32_t read32(uint32_t addr) const;
    void write8 (uint32_t addr, uint8_t  val);
    void write16(uint32_t addr, uint16_t val);
    void write32(uint32_t addr, uint32_t val);
    
    // MMIO registration: any access inside [start, end] triggers callback
    using MMIOReadFunc  = uint32_t (*)(uint32_t addr, void* userData);
    using MMIOWriteFunc = void     (*)(uint32_t addr, uint32_t val, void* userData);
    
    void registerMMIO(uint32_t start, uint32_t end, MMIOReadFunc r, MMIOWriteFunc w, void* userData);
    
    uint8_t* rawRAM() { return m_ram.data(); }
    size_t ramSize() const { return m_ram.size(); }
    
private:
    std::vector<uint8_t> m_ram;
    std::vector<uint8_t> m_rom;
    uint32_t m_romBase = 0;
    uint32_t m_romMask = 0;
    
    struct MMIORegion {
        uint32_t start;
        uint32_t end;
        MMIOReadFunc read;
        MMIOWriteFunc write;
        void* userData;
    };
    std::vector<MMIORegion> m_mmioRegions;
    
    const MMIORegion* findMMIO(uint32_t addr) const;
    MMIORegion* findMMIO(uint32_t addr);
};

} // namespace quantel
