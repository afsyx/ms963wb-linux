// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QWidget>

class QCheckBox;

namespace ms963wb {

class DeviceModel;

// Fareyi Linux'ta destekleyen arka plan (systemd kullanıcı) servisleri: gerçek basılı tutma (havit-hold)
// ve orta tuş çift basma filtresi (havit-bounce).
class ServicesTab : public QWidget {
    Q_OBJECT
public:
    explicit ServicesTab(DeviceModel* model, QWidget* parent = nullptr);

    void reloadFromModel();
    bool useHoldService() const;
    void setUseHoldService(bool enabled);

signals:
    // Basılı tutma tercihi fareye yazılacak tuş haritasını değiştirir.
    void profileModified();

private:
    DeviceModel* model_ = nullptr;
    QCheckBox* holdServiceCheck_ = nullptr;
    QCheckBox* bounceCheck_ = nullptr;
    bool updatingUi_ = false;
};

}  // namespace ms963wb
