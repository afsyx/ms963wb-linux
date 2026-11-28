// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/LedTab.hpp"
#include "core/I18n.hpp"

#include <QGroupBox>
#include <QLabel>
#include <QRadioButton>
#include <QVBoxLayout>

namespace ms963wb {

namespace {

struct LedOption {
    LedMode mode;
    const char16_t* title;
    const char16_t* desc;
};

constexpr std::array<LedOption, 6> kLedOptions = {{
    {LedMode::Neon,      u"Neon (Varsayılan)",      u"Renkler art arda hızlıca akar."},
    {LedMode::Breathing, u"Breathing (Nefes)",      u"Işık nefes alır gibi yavaşça artıp azalır."},
    {LedMode::Flicker,   u"Flicker (Titreşim)",     u"Renkler yavaşça tek tek akar."},
    {LedMode::FlowWater, u"Flow Water (Akış)",      u"Tek renk dolar, sonra azalıp bir sonraki renge geçer."},
    {LedMode::Ambilight, u"Ambilight",              u"Renkler arasında yavaş geçiş yapar."},
    {LedMode::Off,       u"Kapalı",                 u"Tüm LED aydınlatmasını kapatır (pil tasarrufu sağlar)."},
}};

}  // namespace

LedTab::LedTab(DeviceModel* model, QWidget* parent)
    : QWidget(parent), model_(model) {
    auto* root = new QVBoxLayout(this);

    auto* box = new QGroupBox(TR(u"LED Aydınlatma Efekti"), this);
    auto* lay = new QVBoxLayout(box);

    for (size_t i = 0; i < kLedOptions.size(); ++i) {
        auto* rb = new QRadioButton(TR(kLedOptions[i].title), box);
        modeRadios_[i] = rb;
        lay->addWidget(rb);
        const LedMode mode = kLedOptions[i].mode;
        connect(rb, &QRadioButton::toggled, this, [this, mode](bool checked) {
            if (checked && !updatingUi_) {
                onModeSelected(mode);
            }
        });
    }
    root->addWidget(box);

    descLabel_ = new QLabel(this);
    descLabel_->setWordWrap(true);
    descLabel_->setFrameStyle(QFrame::StyledPanel | QFrame::Sunken);
    descLabel_->setContentsMargins(8, 8, 8, 8);
    root->addWidget(descLabel_);
    root->addStretch();

    reloadFromModel();
}

void LedTab::reloadFromModel() {
    if (!model_) return;
    updatingUi_ = true;
    const LedMode mode = model_->activeProfile().ledMode;
    const size_t idx = static_cast<size_t>(mode) < modeRadios_.size() ? static_cast<size_t>(mode) : 0;
    modeRadios_[idx]->setChecked(true);
    updateDescription(mode);
    updatingUi_ = false;
}

LedMode LedTab::ledMode() const {
    for (size_t i = 0; i < modeRadios_.size(); ++i) {
        if (modeRadios_[i]->isChecked()) {
            return kLedOptions[i].mode;
        }
    }
    return LedMode::Neon;
}

void LedTab::setLedMode(LedMode mode) {
    const size_t idx = static_cast<size_t>(mode);
    if (idx < modeRadios_.size()) {
        modeRadios_[idx]->setChecked(true);
    }
}

void LedTab::onModeSelected(LedMode mode) {
    if (!model_) return;
    model_->activeProfile().ledMode = mode;
    updateDescription(mode);
    emit profileModified();
}

void LedTab::updateDescription(LedMode mode) {
    const size_t idx = static_cast<size_t>(mode) < kLedOptions.size() ? static_cast<size_t>(mode) : 0;
    descLabel_->setText(TR(kLedOptions[idx].desc));
}

}  // namespace ms963wb
