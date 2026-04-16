#include "logic_engine.hpp"
#include <cstring>

namespace quantel {

LogicEngine::LogicEngine() {
    m_frameStore.resize(FrameStoreDesc::FRAME_SIZE, 0);
}

void LogicEngine::addCard(const LogicCardConfig& cfg) {
    m_cards.push_back(cfg);
}

void LogicEngine::writeCommand(uint32_t addr, uint16_t value) {
    if (addr == 0xF00000) {
        m_commandReg = value;
    } else if (addr == 0xF00002) {
        m_dataReg = value;
    } else {
        // Additional command registers for filter/combiner cards
        m_commandReg = value;
    }
}

uint16_t LogicEngine::readStatus(uint32_t addr) const {
    (void)addr;
    return static_cast<uint16_t>(m_statusReg & 0xFFFF);
}

LogicSimulationParams LogicEngine::buildParams() const {
    LogicSimulationParams p{};
    p.frameWidth = FrameStoreDesc::WIDTH;
    p.frameHeight = FrameStoreDesc::HEIGHT;
    p.activeCards = 0;
    for (size_t i = 0; i < m_cards.size() && i < 32; ++i) {
        p.activeCards |= (1u << static_cast<uint32_t>(i));
    }
    p.cpuCommandWord = m_commandReg;
    p.cpuDataWord = m_dataReg;
    p.gateDelayNs = 10.0f; // 74-series typical
    return p;
}

void LogicEngine::injectTabletData(uint16_t x, uint16_t y, uint16_t pressure, uint16_t flags) {
    uint32_t word = (static_cast<uint32_t>(flags) << 24) |
                    (static_cast<uint32_t>(pressure) << 16) |
                    (static_cast<uint32_t>(y) << 8) |
                    static_cast<uint32_t>(x);
    m_tabletFIFO.push_back(word);
    if (m_tabletFIFO.size() > 64) {
        m_tabletFIFO.erase(m_tabletFIFO.begin());
    }
}

} // namespace quantel
