// SPDX-License-Identifier: AGPL-3.0-only
#include "core/HidTransport.hpp"

#include <QThread>

namespace ms963wb {

void HidTransport::sleepMs(uint32_t ms) {
    if (ms > 0) {
        QThread::msleep(ms);
    }
}

std::unique_ptr<HidTransport> HidTransport::createWriteSessionTransport() {
    return nullptr;
}

}  // namespace ms963wb
