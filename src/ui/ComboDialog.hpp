// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QDialog>
#include <cstdint>

class QCheckBox;
class QComboBox;
class QDialogButtonBox;
class QLabel;

namespace ms963wb {

class ComboDialog : public QDialog {
    Q_OBJECT

public:
    explicit ComboDialog(uint8_t initialModifiers = 0, uint8_t initialHidKey = 0, QWidget* parent = nullptr);

    uint8_t modifiers() const;
    uint8_t hidKey() const;

    void setCombo(uint8_t modifiers, uint8_t hidKey);
    static QString formatCombo(uint8_t modifiers, uint8_t hidKey);

protected:
    void keyPressEvent(QKeyEvent* event) override;
    // KDE'deki kısayol yakalama gibi: pencere açıkken klavye yalnızca bu pencereye gider; odaktaki
    // liste/onay kutusu tuşları yutamaz.
    void showEvent(QShowEvent* event) override;
    void hideEvent(QHideEvent* event) override;

private:
    void updatePreview();

    QLabel* captureLabel_ = nullptr;
    QCheckBox* ctrlCheck_ = nullptr;
    QCheckBox* shiftCheck_ = nullptr;
    QCheckBox* altCheck_ = nullptr;
    QCheckBox* winCheck_ = nullptr;
    QComboBox* keyCombo_ = nullptr;
    QDialogButtonBox* buttonBox_ = nullptr;
};

}  // namespace ms963wb
