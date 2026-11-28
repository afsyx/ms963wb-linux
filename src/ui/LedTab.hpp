// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/DeviceModel.hpp"

#include <QWidget>
#include <array>

class QLabel;
class QRadioButton;

namespace ms963wb {

class LedTab : public QWidget {
    Q_OBJECT

public:
    explicit LedTab(DeviceModel* model, QWidget* parent = nullptr);

    void reloadFromModel();
    LedMode ledMode() const;
    void setLedMode(LedMode mode);

signals:
    void profileModified();

private:
    void onModeSelected(LedMode mode);
    void updateDescription(LedMode mode);

    DeviceModel* model_ = nullptr;
    bool updatingUi_ = false;
    std::array<QRadioButton*, 6> modeRadios_{};
    QLabel* descLabel_ = nullptr;
};

}  // namespace ms963wb
