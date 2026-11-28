// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/DeviceModel.hpp"

#include <QWidget>
#include <array>

class QButtonGroup;
class QComboBox;
class QPushButton;
class QSpinBox;

namespace ms963wb {

class PerformanceTab : public QWidget {
    Q_OBJECT

public:
    explicit PerformanceTab(DeviceModel* model, QWidget* parent = nullptr);

    void reloadFromModel();

    // Accessors for testing / inspection
    uint16_t dpiValue(size_t stage) const;
    void setDpiStage(size_t stage, uint16_t dpi);
    uint8_t activeDpiStage() const;
    void setActiveDpiStage(uint8_t stage);
    QPushButton* dpiStageButton(size_t stage) const;
    PollingRate pollingRate() const;
    void setPollingRate(PollingRate rate);
    uint8_t lod() const;
    void setLod(uint8_t lod);
    uint16_t fireSpeedMs() const;
    void setFireSpeedMs(uint16_t ms);

signals:
    void profileModified();
    void activeDpiStageActivated(uint8_t stage);

private:
    void syncUiToModel();

    DeviceModel* model_ = nullptr;
    bool updatingUi_ = false;

    QButtonGroup* dpiStageGroup_ = nullptr;
    std::array<QPushButton*, kDpiStageCount> dpiStageButtons_{};
    std::array<QSpinBox*, kDpiStageCount> dpiSpins_{};
    QComboBox* pollingCombo_ = nullptr;
    QComboBox* lodCombo_ = nullptr;
    QSpinBox* fireSpeedSpin_ = nullptr;
};

}  // namespace ms963wb
