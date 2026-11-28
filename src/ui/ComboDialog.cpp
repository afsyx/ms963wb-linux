// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/ComboDialog.hpp"
#include "core/I18n.hpp"
#include "core/KeyCodes.hpp"
#include "core/Types.hpp"

#include <QCheckBox>
#include <QComboBox>
#include <QDialogButtonBox>
#include <QFormLayout>
#include <QHBoxLayout>
#include <QKeyEvent>
#include <QLabel>
#include <QPushButton>
#include <QVBoxLayout>

namespace ms963wb {

ComboDialog::ComboDialog(uint8_t initialModifiers, uint8_t initialHidKey, QWidget* parent)
    : QDialog(parent) {
    setWindowTitle(TR(u"Tuş Kombinasyonu"));
    setMinimumWidth(360);

    auto* root = new QVBoxLayout(this);

    auto* hint = new QLabel(
        TR(u"Klavyenizde atamak istediğiniz tuşa (veya Ctrl/Shift/Alt ile kombinasyona) basın. "
                       u"Doğru görününce Tamam'a tıklayın. Esc: iptal. Listeden de seçebilirsiniz:"),
        this);
    hint->setWordWrap(true);
    root->addWidget(hint);

    captureLabel_ = new QLabel(this);
    captureLabel_->setAlignment(Qt::AlignCenter);
    captureLabel_->setFrameStyle(QFrame::StyledPanel | QFrame::Sunken);
    captureLabel_->setMinimumHeight(44);
    QFont f = captureLabel_->font();
    f.setBold(true);
    f.setPointSize(f.pointSize() + 2);
    captureLabel_->setFont(f);
    root->addWidget(captureLabel_);

    auto* modRow = new QHBoxLayout();
    ctrlCheck_ = new QCheckBox(QStringLiteral("Ctrl"), this);
    shiftCheck_ = new QCheckBox(QStringLiteral("Shift"), this);
    altCheck_ = new QCheckBox(QStringLiteral("Alt"), this);
    winCheck_ = new QCheckBox(QStringLiteral("Win / Super"), this);
    modRow->addWidget(ctrlCheck_);
    modRow->addWidget(shiftCheck_);
    modRow->addWidget(altCheck_);
    modRow->addWidget(winCheck_);
    root->addLayout(modRow);

    auto* form = new QFormLayout();
    keyCombo_ = new QComboBox(this);
    keyCombo_->addItem(TR(u"(Tuş Yok)"), 0);
    for (const auto& entry : KeyCodes::table()) {
        // Keyboard usages including F13-F24 (0x04..0x73) for Singlecomb
        if (entry.hidCode >= 0x04 && entry.hidCode <= 0x73) {
            keyCombo_->addItem(QString::fromLatin1(entry.name), static_cast<int>(entry.hidCode));
        }
    }
    form->addRow(TR(u"Tuş:"), keyCombo_);
    root->addLayout(form);

    buttonBox_ = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, this);
    buttonBox_->button(QDialogButtonBox::Ok)->setText(TR(u"Tamam"));
    buttonBox_->button(QDialogButtonBox::Cancel)->setText(TR(u"İptal"));
    connect(buttonBox_, &QDialogButtonBox::accepted, this, &QDialog::accept);
    connect(buttonBox_, &QDialogButtonBox::rejected, this, &QDialog::reject);
    root->addWidget(buttonBox_);

    connect(ctrlCheck_, &QCheckBox::toggled, this, &ComboDialog::updatePreview);
    connect(shiftCheck_, &QCheckBox::toggled, this, &ComboDialog::updatePreview);
    connect(altCheck_, &QCheckBox::toggled, this, &ComboDialog::updatePreview);
    connect(winCheck_, &QCheckBox::toggled, this, &ComboDialog::updatePreview);
    connect(keyCombo_, &QComboBox::currentIndexChanged, this, &ComboDialog::updatePreview);

    setCombo(initialModifiers, initialHidKey);
}

uint8_t ComboDialog::modifiers() const {
    uint8_t mask = ModNone;
    if (ctrlCheck_->isChecked()) mask |= ModCtrl;
    if (shiftCheck_->isChecked()) mask |= ModShift;
    if (altCheck_->isChecked()) mask |= ModAlt;
    if (winCheck_->isChecked()) mask |= ModWin;
    return mask;
}

uint8_t ComboDialog::hidKey() const {
    return static_cast<uint8_t>(keyCombo_->currentData().toUInt());
}

void ComboDialog::setCombo(uint8_t mods, uint8_t key) {
    ctrlCheck_->setChecked((mods & ModCtrl) != 0);
    shiftCheck_->setChecked((mods & ModShift) != 0);
    altCheck_->setChecked((mods & ModAlt) != 0);
    winCheck_->setChecked((mods & ModWin) != 0);

    const int idx = keyCombo_->findData(static_cast<int>(key));
    keyCombo_->setCurrentIndex(idx >= 0 ? idx : 0);
    updatePreview();
}

QString ComboDialog::formatCombo(uint8_t mods, uint8_t key) {
    QStringList parts;
    if (mods & ModCtrl) parts.append(QStringLiteral("Ctrl"));
    if (mods & ModShift) parts.append(QStringLiteral("Shift"));
    if (mods & ModAlt) parts.append(QStringLiteral("Alt"));
    if (mods & ModWin) parts.append(QStringLiteral("Win"));
    if (key != 0) parts.append(KeyCodes::nameFromHid(key));
    return parts.isEmpty() ? TR(u"(Atanmamış)") : parts.join(QStringLiteral(" + "));
}

void ComboDialog::keyPressEvent(QKeyEvent* event) {
    if (event->isAutoRepeat()) {
        return;
    }
    const int k = event->key();
    if (k == Qt::Key_Escape && event->modifiers() == Qt::NoModifier) {
        QDialog::keyPressEvent(event);
        return;
    }

    uint8_t mods = ModNone;
    if (event->modifiers() & Qt::ControlModifier) mods |= ModCtrl;
    if (event->modifiers() & Qt::ShiftModifier) mods |= ModShift;
    if (event->modifiers() & Qt::AltModifier) mods |= ModAlt;
    if (event->modifiers() & Qt::MetaModifier) mods |= ModWin;

    // Ignore pure modifier press until a regular key is pressed (still update modifier boxes)
    if (k == Qt::Key_Control || k == Qt::Key_Shift || k == Qt::Key_Alt ||
        k == Qt::Key_Meta || k == Qt::Key_Super_L || k == Qt::Key_Super_R) {
        // Yalnız modifier basıldı: önceki tuşu temizle (yoksa eski tuş + yeni modifier karışır).
        // Ctrl'e sonra C basılırsa aşağıdaki dal (Ctrl, C) olarak üzerine yazar.
        // Modifier'ı tuşun kendisinden türet: bazı platformlarda basış olayının modifiers() değeri
        // o tuşu henüz içermez.
        if (k == Qt::Key_Control) mods |= ModCtrl;
        if (k == Qt::Key_Shift) mods |= ModShift;
        if (k == Qt::Key_Alt) mods |= ModAlt;
        if (k == Qt::Key_Meta || k == Qt::Key_Super_L || k == Qt::Key_Super_R) mods |= ModWin;
        setCombo(mods, 0);
        event->accept();
        return;
    }

    if (const auto hid = KeyCodes::hidFromQtKey(k)) {
        if (*hid >= 0x04 && *hid <= 0x73) {
            setCombo(mods, *hid);
            event->accept();
            return;
        }
    }
    QDialog::keyPressEvent(event);
}

void ComboDialog::showEvent(QShowEvent* event) {
    QDialog::showEvent(event);
    grabKeyboard();
}

void ComboDialog::hideEvent(QHideEvent* event) {
    releaseKeyboard();
    QDialog::hideEvent(event);
}

void ComboDialog::updatePreview() {
    const uint8_t mods = modifiers();
    const uint8_t key = hidKey();
    captureLabel_->setText(formatCombo(mods, key));
    buttonBox_->button(QDialogButtonBox::Ok)->setEnabled(mods != 0 || key != 0);
}

}  // namespace ms963wb
