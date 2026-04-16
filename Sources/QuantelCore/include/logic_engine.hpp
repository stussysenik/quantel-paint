#pragma once

#include <cstdint>
#include <vector>
#include <memory>

namespace quantel {

// Configuration for one "logic card" simulation on the GPU
struct LogicCardConfig {
    uint32_t threadCount;      // How many GPU threads simulate this card
    uint32_t gateCount;        // Number of gates / PAL terms
    uint32_t inputBufferSize;  // Bytes of input state per thread
    uint32_t outputBufferSize; // Bytes of output state per thread
};

// The frame store mirrors the original Quantel video memory layout.
// DPB-7001 used interleaved banks for 720×576 PAL frame stores.
// We use a larger buffer to hold multiple planes (Y, A, B, Key).
struct FrameStoreDesc {
    static constexpr uint32_t WIDTH  = 720;
    static constexpr uint32_t HEIGHT = 576;
    static constexpr uint32_t PLANES = 4; // Y, A, B, Key
    static constexpr uint32_t BYTES_PER_PIXEL = 4;
    static constexpr uint32_t FRAME_SIZE = WIDTH * HEIGHT * BYTES_PER_PIXEL;
};

// Interface between the C++ emulator state and the Metal compute pipeline.
// This struct is passed to Swift/Metal to configure the simulation kernel.
struct LogicSimulationParams {
    uint32_t frameWidth;
    uint32_t frameHeight;
    uint32_t activeCards; // bit mask of enabled logic cards
    uint32_t cpuCommandWord; // Last MMIO command written by 68k
    uint32_t cpuDataWord;    // Associated data word
    float gateDelayNs;       // Simulated propagation delay for this tick
};

class LogicEngine {
public:
    LogicEngine();
    
    void addCard(const LogicCardConfig& cfg);
    
    // Frame store access (CPU side)
    uint8_t* frameStorePtr() { return m_frameStore.data(); }
    size_t frameStoreSize() const { return m_frameStore.size(); }
    
    // Swift-safe copy methods (avoids interior-pointer interop restrictions)
    void frameStoreCopyOut(void* dst) const {
        std::memcpy(dst, m_frameStore.data(), m_frameStore.size());
    }
    void frameStoreCopyIn(const void* src) {
        std::memcpy(m_frameStore.data(), src, m_frameStore.size());
    }
    
    // MMIO hook: the 68k writes command words here
    void writeCommand(uint32_t addr, uint16_t value);
    uint16_t readStatus(uint32_t addr) const;
    
    // Prepare GPU simulation parameters for this field/frame tick
    LogicSimulationParams buildParams() const;
    
    // Serial DMA simulation: e.g. tablet coordinate injection
    void injectTabletData(uint16_t x, uint16_t y, uint16_t pressure, uint16_t flags);
    
private:
    std::vector<LogicCardConfig> m_cards;
    std::vector<uint8_t> m_frameStore;
    uint32_t m_commandReg = 0;
    uint32_t m_dataReg = 0;
    uint32_t m_statusReg = 0;
    
    // Simulated tablet FIFO
    std::vector<uint32_t> m_tabletFIFO;
};

} // namespace quantel
