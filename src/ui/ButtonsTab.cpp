// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/ButtonsTab.hpp"
#include "ui/HoldService.hpp"
#include "core/I18n.hpp"
#include "ui/ComboDialog.hpp"

#include <QCheckBox>
#include <QComboBox>
#include <QFormLayout>
#include <QGroupBox>
#include <QHBoxLayout>
#include <QLabel>
#include <QMessageBox>
#include <QSignalBlocker>
#include <QListWidget>
#include <QPushButton>
#include <QStackedWidget>
#include <QVBoxLayout>

namespace ms963wb {

namespace {

struct FuncOption {
    ButtonFuncId id;
    const char16_t* label;
};

struct KdeKeyPreset {
    uint8_t modifiers;
    uint8_t hidKey;
    const char16_t* label;
};

const std::vector<FuncOption>& basicOptions() {
    static const std::vector<FuncOption> kOpts = {
        {ButtonFuncId::LeftClick,   u"Sol Tık"},
        {ButtonFuncId::RightClick,  u"Sağ Tık"},
        {ButtonFuncId::MiddleClick, u"Orta Tık"},
        {ButtonFuncId::Forward,     u"İleri"},
        {ButtonFuncId::Backward,    u"Geri"},
        {ButtonFuncId::ScrollUp,    u"Yukarı Kaydır"},
        {ButtonFuncId::ScrollDown,  u"Aşağı Kaydır"},
        {ButtonFuncId::DpiUp,       u"DPI +"},
        {ButtonFuncId::DpiDown,     u"DPI -"},
        {ButtonFuncId::DpiCycle,    u"DPI Döngüsü"},
        {ButtonFuncId::Fire,        u"Ateş (Seri Tık)"},
        {ButtonFuncId::Disable,     u"Tuşu Devre Dışı Bırak"},
    };
    return kOpts;
}

const std::vector<FuncOption>& mediaOptions() {
    static const std::vector<FuncOption> kOpts = {
        {ButtonFuncId::MediaPlay,   u"Oynat / Duraklat"},
        {ButtonFuncId::MediaStop,   u"Durdur"},
        {ButtonFuncId::MediaPrev,   u"Önceki Parça"},
        {ButtonFuncId::MediaNext,   u"Sonraki Parça"},
        {ButtonFuncId::VolumeUp,    u"Ses +"},
        {ButtonFuncId::VolumeDown,  u"Ses -"},
        {ButtonFuncId::VolumeMute,  u"Sessiz"},
        {ButtonFuncId::MediaPlayer, u"Medya Oynatıcı"},
    };
    return kOpts;
}

const std::vector<FuncOption>& advancedOptions() {
    static const std::vector<FuncOption> kOpts = {
        {ButtonFuncId::Cut,         u"Kes (Ctrl+X)"},
        {ButtonFuncId::Copy,        u"Kopyala (Ctrl+C)"},
        {ButtonFuncId::Paste,       u"Yapıştır (Ctrl+V)"},
        {ButtonFuncId::Undo,        u"Geri Al (Ctrl+Z)"},
        {ButtonFuncId::SelectAll,   u"Tümünü Seç (Ctrl+A)"},
        {ButtonFuncId::Find,        u"Bul (Ctrl+F)"},
        {ButtonFuncId::NewDoc,      u"Yeni (Ctrl+N)"},
        {ButtonFuncId::Print,       u"Yazdır (Ctrl+P)"},
        {ButtonFuncId::Save,        u"Kaydet (Ctrl+S)"},
        {ButtonFuncId::CloseWindow, u"Pencereyi Kapat (Alt+F4)"},
        {ButtonFuncId::LockPc,      u"Bilgisayarı Kilitle (Win+L)"},
        {ButtonFuncId::RunDialog,   u"Çalıştır (Win+R)"},
        {ButtonFuncId::ShowDesktop, u"Masaüstünü Göster (Win+D)"},
        {ButtonFuncId::WinKey,      u"Win Tuşu"},
        {ButtonFuncId::MinimizeAll, u"Tümünü Küçült (Win+M)"},
        {ButtonFuncId::AltTab,      u"Uygulama Değiştir (Alt+Tab)"},
        {ButtonFuncId::WinSearch,   u"Arama (Win+Q)"},
        {ButtonFuncId::ZoomIn,      u"Yakınlaştır (Win++)"},
        {ButtonFuncId::ZoomOut,     u"Uzaklaştır (Win+-)"},
    };
    return kOpts;
}

// Ordered from F24 down to F13 so lower F13..F16 remain free for user preferences,
// plus fallback Ctrl+Alt+Shift combos in case a host/firmware filters F13-F24.
const std::vector<KdeKeyPreset>& kdeKeyPresets() {
    static const std::vector<KdeKeyPreset> kPresets = {
        {ModNone, 0x73, u"F24 (Önerilen — KDE/KWin)"},
        {ModNone, 0x72, u"F23 (Önerilen — KDE/KWin)"},
        {ModNone, 0x71, u"F22"},
        {ModNone, 0x70, u"F21"},
        {ModNone, 0x6F, u"F20"},
        {ModNone, 0x6E, u"F19"},
        {ModNone, 0x6D, u"F18"},
        {ModNone, 0x6C, u"F17"},
        {ModNone, 0x6B, u"F16"},
        {ModNone, 0x6A, u"F15"},
        {ModNone, 0x69, u"F14"},
        {ModNone, 0x68, u"F13"},
        {ModCtrl | ModAlt | ModShift, 0x45, u"Yedek: Ctrl + Alt + Shift + F12"},
        {ModCtrl | ModAlt | ModShift, 0x44, u"Yedek: Ctrl + Alt + Shift + F11"},
        {ModCtrl | ModAlt | ModShift, 0x43, u"Yedek: Ctrl + Alt + Shift + F10"},
        {ModCtrl | ModAlt | ModShift, 0x42, u"Yedek: Ctrl + Alt + Shift + F9"},
    };
    return kPresets;
}

int findKdePresetIndex(uint8_t mods, uint8_t key) {
    const auto& presets = kdeKeyPresets();
    for (size_t i = 0; i < presets.size(); ++i) {
        if (presets[i].modifiers == mods && presets[i].hidKey == key) {
            return static_cast<int>(i);
        }
    }
    return -1;
}

QString labelFromOptions(const std::vector<FuncOption>& opts, ButtonFuncId id) {
    for (const auto& o : opts) {
        if (o.id == id) {
            return TR(o.label);
        }
    }
    return {};
}

}  // namespace

ButtonsTab::ButtonsTab(DeviceModel* model, QWidget* parent)
    : QWidget(parent), model_(model) {
    auto* root = new QVBoxLayout(this);

    auto* split = new QHBoxLayout();
    root->addLayout(split, 1);

    // Left: 6 physical buttons
    auto* leftBox = new QGroupBox(TR(u"Fiziksel Fare Tuşları (6 Tuş)"), this);
    auto* leftLayout = new QVBoxLayout(leftBox);
    buttonList_ = new QListWidget(leftBox);
    buttonList_->setMinimumWidth(260);
    for (size_t i = 0; i < kButtonCount; ++i) {
        buttonList_->addItem(buttonDisplayName(i));
    }
    leftLayout->addWidget(buttonList_);
    split->addWidget(leftBox, 1);

    // Right: Assignment editor
    auto* rightBox = new QGroupBox(TR(u"Tuş Atama Paneli"), this);
    auto* rightLayout = new QVBoxLayout(rightBox);

    selectedTitle_ = new QLabel(rightBox);
    QFont titleFont = selectedTitle_->font();
    titleFont.setBold(true);
    selectedTitle_->setFont(titleFont);
    rightLayout->addWidget(selectedTitle_);

    auto* catForm = new QFormLayout();
    categoryCombo_ = new QComboBox(rightBox);
    categoryCombo_->addItem(TR(u"Temel İşlevler"), PageBasic);
    categoryCombo_->addItem(TR(u"Tuş Kombinasyonu"), PageCombo);
    categoryCombo_->addItem(TR(u"Multimedya"), PageMedia);
    categoryCombo_->addItem(TR(u"Gelişmiş Kısayollar"), PageAdvanced);
    categoryCombo_->addItem(TR(u"Makro"), PageMacro);
    categoryCombo_->addItem(TR(u"KDE / Özel Tuşlar (F24–F13)"), PageKdeKeys);
    catForm->addRow(TR(u"Kategori:"), categoryCombo_);
    rightLayout->addLayout(catForm);

    stack_ = new QStackedWidget(rightBox);
    rightLayout->addWidget(stack_);

    // Page 0: Basic
    auto* pBasic = new QWidget(stack_);
    auto* pBasicLayout = new QFormLayout(pBasic);
    basicCombo_ = new QComboBox(pBasic);
    for (const auto& o : basicOptions()) {
        basicCombo_->addItem(TR(o.label), static_cast<uint>(o.id));
    }
    pBasicLayout->addRow(TR(u"İşlev:"), basicCombo_);
    stack_->addWidget(pBasic);

    // Page 1: Key Combination
    auto* pCombo = new QWidget(stack_);
    auto* pComboLayout = new QVBoxLayout(pCombo);
    comboPreview_ = new QLabel(TR(u"(Atanmamış)"), pCombo);
    comboPreview_->setFrameStyle(QFrame::StyledPanel | QFrame::Sunken);
    comboPreview_->setAlignment(Qt::AlignCenter);
    comboPreview_->setMinimumHeight(36);
    comboCaptureBtn_ = new QPushButton(TR(u"Tuş Kombinasyonu Yakala..."), pCombo);
    pComboLayout->addWidget(comboPreview_);
    pComboLayout->addWidget(comboCaptureBtn_);
    pComboLayout->addStretch();
    stack_->addWidget(pCombo);

    // Page 2: Multimedia
    auto* pMedia = new QWidget(stack_);
    auto* pMediaLayout = new QFormLayout(pMedia);
    mediaCombo_ = new QComboBox(pMedia);
    for (const auto& o : mediaOptions()) {
        mediaCombo_->addItem(TR(o.label), static_cast<uint>(o.id));
    }
    pMediaLayout->addRow(TR(u"Medya İşlevi:"), mediaCombo_);
    stack_->addWidget(pMedia);

    // Page 3: Advanced
    auto* pAdv = new QWidget(stack_);
    auto* pAdvLayout = new QFormLayout(pAdv);
    advancedCombo_ = new QComboBox(pAdv);
    for (const auto& o : advancedOptions()) {
        advancedCombo_->addItem(TR(o.label), static_cast<uint>(o.id));
    }
    pAdvLayout->addRow(TR(u"Kısayol:"), advancedCombo_);
    stack_->addWidget(pAdv);

    // Page 4: Macro
    auto* pMacro = new QWidget(stack_);
    auto* pMacroLayout = new QFormLayout(pMacro);
    macroCombo_ = new QComboBox(pMacro);
    pMacroLayout->addRow(TR(u"Makro Seç:"), macroCombo_);
    stack_->addWidget(pMacro);

    // Page 5: KDE / Special F24-F13 + fallback combos
    auto* pKde = new QWidget(stack_);
    auto* pKdeLayout = new QVBoxLayout(pKde);
    auto* kdeForm = new QFormLayout();
    kdeKeyCombo_ = new QComboBox(pKde);
    const auto& presets = kdeKeyPresets();
    for (size_t i = 0; i < presets.size(); ++i) {
        kdeKeyCombo_->addItem(TR(presets[i].label), static_cast<int>(i));
    }
    kdeForm->addRow(TR(u"Hazır Tuş:"), kdeKeyCombo_);
    pKdeLayout->addLayout(kdeForm);
    auto* kdeHint = new QLabel(
        TR(u"Yan tuşları KDE Plasma / KWin Global Kısayollar ekranında görünür kılmak için "
                       u"F24/F23 (sondan başlayarak) veya yedek Ctrl+Alt+Shift kombinasyonlarını atayabilirsiniz."),
        pKde);
    kdeHint->setWordWrap(true);
    kdeHint->setEnabled(false);
    pKdeLayout->addWidget(kdeHint);
    pKdeLayout->addStretch();
    stack_->addWidget(pKde);

    rightLayout->addStretch();
    split->addWidget(rightBox, 2);

    // Key-hold background service preference
    holdServiceCheck_ = new QCheckBox(
        TR(u"Klavye tuşlarında gerçek basılı tutma (systemd arka plan servisi)"), this);
    holdServiceCheck_->setChecked(true);
    auto* holdHint = new QLabel(
        TR(u"İşaretliyken klavye atanan tuşlar basılı tutulduğunda tuş basılı kalır (arka planda havit-hold çalışır). "
           u"Kapatılırsa atama doğrudan fareye yazılır (tek vuruş)."),
        this);
    holdHint->setWordWrap(true);
    holdHint->setEnabled(false);
    root->addWidget(holdServiceCheck_);
    root->addWidget(holdHint);

    // Orta tuş çift basma filtresi (ayrı servis; varsayılan kapalı)
    bounceCheck_ = new QCheckBox(
        TR(u"Orta tuşun kendiliğinden çift basmasını engelle (arka plan servisi)"), this);
    bounceCheck_->setChecked(HoldService::bounceEnabled());
    auto* bounceHint = new QLabel(
        TR(u"Yalnızca orta tuşu etkiler. Eskimiş ya da hatalı üretilmiş bir orta tuş, bırakıldıktan birkaç milisaniye sonra kendiliğinden "
           u"ikinci bir basış sinyali gönderebilir; tek tıklama çift algılanır. Bu filtre bırakmayı izleyen 40 ms "
           u"içindeki basışları yok sayar. Bu süre bilinçli bir tıklama için fazla kısa olduğundan yalnızca bu fiziksel "
           u"tekrarı engeller, normal kullanımı etkilemez."),
        this);
    bounceHint->setWordWrap(true);
    bounceHint->setEnabled(false);
    root->addWidget(bounceCheck_);
    root->addWidget(bounceHint);

    // Validation banner
    validationLabel_ = new QLabel(this);
    validationLabel_->setWordWrap(true);
    validationLabel_->setStyleSheet(
        QStringLiteral("QLabel { color: #b71c1c; background: #ffebee; border: 1px solid #ef9a9a; "
                       "padding: 6px; border-radius: 4px; }"));
    validationLabel_->setVisible(false);
    root->addWidget(validationLabel_);

    connect(buttonList_, &QListWidget::currentRowChanged, this, &ButtonsTab::populateEditorForButton);
    connect(categoryCombo_, &QComboBox::currentIndexChanged, this, [this](int idx) {
        if (updatingUi_) return;
        stack_->setCurrentIndex(idx);
        applyEditorSelection();
    });
    connect(basicCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) applyEditorSelection();
    });
    connect(mediaCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) applyEditorSelection();
    });
    connect(advancedCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) applyEditorSelection();
    });
    connect(macroCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) applyEditorSelection();
    });
    connect(kdeKeyCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) applyEditorSelection();
    });
    connect(comboCaptureBtn_, &QPushButton::clicked, this, &ButtonsTab::onCaptureComboClicked);
    connect(bounceCheck_, &QCheckBox::toggled, this, [this](bool checked) {
        if (updatingUi_) return;
        QString msg;
        if (!HoldService::setBounce(checked, &msg)) {
            QMessageBox::warning(this, TR(u"Orta tuş filtresi"), msg);
            const QSignalBlocker block(bounceCheck_);
            bounceCheck_->setChecked(HoldService::bounceEnabled());
        }
    });
    connect(holdServiceCheck_, &QCheckBox::toggled, this, [this](bool checked) {
        if (updatingUi_ || !model_) return;
        model_->setUseHoldService(checked);
        emit profileModified();
    });

    reloadFromModel();
}

QString ButtonsTab::buttonDisplayName(size_t uiIndex) {
    switch (uiIndex) {
        case 0: return TR(u"1. Sol Tık");
        case 1: return TR(u"2. Sağ Tık");
        case 2: return TR(u"3. Orta Tık");
        case 3: return TR(u"4. İleri (Yan Ön)");
        case 4: return TR(u"5. Geri (Yan Arka)");
        case 5: return TR(u"6. DPI Tuşu");
        default: return TR(u"Tuş %1").arg(uiIndex + 1);
    }
}

QString ButtonsTab::describeBinding(const ButtonBinding& binding, const DeviceModel& model) {
    if (binding.funcId == ButtonFuncId::KeyCombo) {
        if (binding.comboModifiers == ModNone && binding.comboHidKey >= 0x68 && binding.comboHidKey <= 0x73) {
            return TR(u"KDE Tuşu: %1")
                .arg(ComboDialog::formatCombo(binding.comboModifiers, binding.comboHidKey));
        }
        return TR(u"Kombinasyon: %1")
            .arg(ComboDialog::formatCombo(binding.comboModifiers, binding.comboHidKey));
    }
    if (binding.funcId == ButtonFuncId::Macro) {
        if (const auto m = model.findMacroById(binding.macroId)) {
            return TR(u"Makro: %1").arg(m->name);
        }
        return TR(u"Makro: (Seçilmedi)");
    }
    if (const QString s = labelFromOptions(basicOptions(), binding.funcId); !s.isEmpty()) return s;
    if (const QString s = labelFromOptions(mediaOptions(), binding.funcId); !s.isEmpty()) return s;
    if (const QString s = labelFromOptions(advancedOptions(), binding.funcId); !s.isEmpty()) return s;
    return TR(u"Özel (0x%1)").arg(static_cast<uint>(binding.funcId), 2, 16, QLatin1Char('0'));
}

ButtonsTab::CategoryPage ButtonsTab::categoryForBinding(const ButtonBinding& binding) {
    if (binding.funcId == ButtonFuncId::KeyCombo) {
        if (findKdePresetIndex(binding.comboModifiers, binding.comboHidKey) >= 0) {
            return PageKdeKeys;
        }
        return PageCombo;
    }
    if (binding.funcId == ButtonFuncId::Macro) return PageMacro;
    if (!labelFromOptions(mediaOptions(), binding.funcId).isEmpty()) return PageMedia;
    if (!labelFromOptions(advancedOptions(), binding.funcId).isEmpty()) return PageAdvanced;
    return PageBasic;
}

void ButtonsTab::reloadFromModel() {
    refreshMacroList();
    updateListLabels();
    if (model_ && holdServiceCheck_) {
        updatingUi_ = true;
        holdServiceCheck_->setChecked(model_->useHoldService());
        updatingUi_ = false;
    }
    const int row = buttonList_->currentRow() >= 0 ? buttonList_->currentRow() : 0;
    buttonList_->setCurrentRow(row);
    populateEditorForButton(row);
    updateValidationBanner();
}

void ButtonsTab::refreshMacroList() {
    updatingUi_ = true;
    const uint32_t prevId = macroCombo_->currentData().toUInt();
    macroCombo_->clear();
    if (!model_ || model_->macros().empty()) {
        macroCombo_->addItem(TR(u"(Kayıtlı makro yok — Makro sekmesinden oluşturun)"), 0u);
        macroCombo_->setEnabled(false);
    } else {
        macroCombo_->setEnabled(true);
        for (const auto& m : model_->macros()) {
            macroCombo_->addItem(m.name, static_cast<uint>(m.id));
        }
        const int idx = macroCombo_->findData(static_cast<uint>(prevId));
        macroCombo_->setCurrentIndex(idx >= 0 ? idx : 0);
    }
    updatingUi_ = false;
    updateListLabels();
}

int ButtonsTab::selectedButtonIndex() const {
    return buttonList_->currentRow();
}

void ButtonsTab::selectButton(int index) {
    if (index >= 0 && static_cast<size_t>(index) < kButtonCount) {
        buttonList_->setCurrentRow(index);
    }
}

bool ButtonsTab::isProfileValid() const {
    return lastValid_;
}

QString ButtonsTab::validationMessage() const {
    return validationLabel_->text();
}

bool ButtonsTab::useHoldService() const {
    return holdServiceCheck_ ? holdServiceCheck_->isChecked() : true;
}

void ButtonsTab::setUseHoldService(bool enabled) {
    if (holdServiceCheck_) {
        holdServiceCheck_->setChecked(enabled);
    }
    if (model_) {
        model_->setUseHoldService(enabled);
    }
}

void ButtonsTab::populateEditorForButton(int index) {
    if (!model_ || index < 0 || static_cast<size_t>(index) >= kButtonCount) {
        return;
    }
    updatingUi_ = true;
    const auto& b = model_->activeProfile().buttons[static_cast<size_t>(index)];
    selectedTitle_->setText(TR(u"Seçili Tuş: %1").arg(buttonDisplayName(static_cast<size_t>(index))));

    const CategoryPage page = categoryForBinding(b);
    categoryCombo_->setCurrentIndex(static_cast<int>(page));
    stack_->setCurrentIndex(static_cast<int>(page));

    if (page == PageBasic) {
        const int idx = basicCombo_->findData(static_cast<uint>(b.funcId));
        basicCombo_->setCurrentIndex(idx >= 0 ? idx : 0);
    } else if (page == PageCombo) {
        comboPreview_->setText(ComboDialog::formatCombo(b.comboModifiers, b.comboHidKey));
    } else if (page == PageMedia) {
        const int idx = mediaCombo_->findData(static_cast<uint>(b.funcId));
        mediaCombo_->setCurrentIndex(idx >= 0 ? idx : 0);
    } else if (page == PageAdvanced) {
        const int idx = advancedCombo_->findData(static_cast<uint>(b.funcId));
        advancedCombo_->setCurrentIndex(idx >= 0 ? idx : 0);
    } else if (page == PageMacro) {
        const int idx = macroCombo_->findData(static_cast<uint>(b.macroId));
        if (idx >= 0) {
            macroCombo_->setCurrentIndex(idx);
        }
    } else if (page == PageKdeKeys) {
        const int idx = findKdePresetIndex(b.comboModifiers, b.comboHidKey);
        kdeKeyCombo_->setCurrentIndex(idx >= 0 ? idx : 0);
    }
    updatingUi_ = false;
}

void ButtonsTab::applyEditorSelection() {
    const int row = buttonList_->currentRow();
    if (!model_ || row < 0 || static_cast<size_t>(row) >= kButtonCount) {
        return;
    }
    auto& b = model_->activeProfile().buttons[static_cast<size_t>(row)];
    const int page = categoryCombo_->currentIndex();

    if (page == PageBasic) {
        b = {static_cast<ButtonFuncId>(basicCombo_->currentData().toUInt()), 0, 0, 0, 0};
    } else if (page == PageCombo) {
        b.funcId = ButtonFuncId::KeyCombo;
        b.macroId = 0;
        if (b.comboModifiers == 0 && b.comboHidKey == 0) {
            comboPreview_->setText(TR(u"(Atanmamış — Yakala düğmesine basın)"));
        } else {
            comboPreview_->setText(ComboDialog::formatCombo(b.comboModifiers, b.comboHidKey));
        }
    } else if (page == PageMedia) {
        b = {static_cast<ButtonFuncId>(mediaCombo_->currentData().toUInt()), 0, 0, 0, 0};
    } else if (page == PageAdvanced) {
        b = {static_cast<ButtonFuncId>(advancedCombo_->currentData().toUInt()), 0, 0, 0, 0};
    } else if (page == PageMacro) {
        const uint32_t mid = macroCombo_->currentData().toUInt();
        b = {ButtonFuncId::Macro, mid, 0, 0, 0};
    } else if (page == PageKdeKeys) {
        const int presetIdx = kdeKeyCombo_->currentData().toInt();
        const auto& presets = kdeKeyPresets();
        if (presetIdx >= 0 && static_cast<size_t>(presetIdx) < presets.size()) {
            b = {ButtonFuncId::KeyCombo, 0, presets[static_cast<size_t>(presetIdx)].modifiers,
                 presets[static_cast<size_t>(presetIdx)].hidKey, 0};
        }
    }

    updateListLabels();
    updateValidationBanner();
    emit profileModified();
}

void ButtonsTab::onCaptureComboClicked() {
    const int row = buttonList_->currentRow();
    if (!model_ || row < 0 || static_cast<size_t>(row) >= kButtonCount) {
        return;
    }
    auto& b = model_->activeProfile().buttons[static_cast<size_t>(row)];
    ComboDialog dlg(b.comboModifiers, b.comboHidKey, this);
    if (dlg.exec() == QDialog::Accepted) {
        b = {ButtonFuncId::KeyCombo, 0, dlg.modifiers(), dlg.hidKey(), 0};
        comboPreview_->setText(ComboDialog::formatCombo(b.comboModifiers, b.comboHidKey));
        updateListLabels();
        updateValidationBanner();
        emit profileModified();
    }
}

void ButtonsTab::updateListLabels() {
    if (!model_) return;
    const auto& p = model_->activeProfile();
    for (size_t i = 0; i < kButtonCount; ++i) {
        auto* item = buttonList_->item(static_cast<int>(i));
        if (item) {
            item->setText(QStringLiteral("%1  —  %2")
                              .arg(buttonDisplayName(i), describeBinding(p.buttons[i], *model_)));
        }
    }
}

void ButtonsTab::updateValidationBanner() {
    if (!model_) return;
    const ValidationResult vr = DeviceModel::validateProfile(model_->activeProfile());
    lastValid_ = vr.ok;
    validationLabel_->setVisible(!vr.ok);
    validationLabel_->setText(vr.error);
    emit validationChanged(vr.ok);
}

}  // namespace ms963wb
