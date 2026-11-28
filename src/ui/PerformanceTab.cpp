// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/PerformanceTab.hpp"
#include "core/I18n.hpp"

#include <QButtonGroup>
#include <QColor>
#include <QComboBox>
#include <QFormLayout>
#include <QGridLayout>
#include <QGroupBox>
#include <QIcon>
#include <QLabel>
#include <QPainter>
#include <QPixmap>
#include <QPushButton>
#include <QSpinBox>
#include <QVBoxLayout>
#include <algorithm>

namespace ms963wb {

namespace {

QIcon makeColorDotIcon(const char* hexColor) {
    QPixmap pm(12, 12);
    pm.fill(Qt::transparent);
    QPainter p(&pm);
    p.setRenderHint(QPainter::Antialiasing, true);
    p.setPen(Qt::NoPen);
    p.setBrush(QColor(QLatin1String(hexColor)));
    p.drawEllipse(1, 1, 10, 10);
    return QIcon(pm);
}

}  // namespace

PerformanceTab::PerformanceTab(DeviceModel* model, QWidget* parent)
    : QWidget(parent), model_(model) {
    auto* root = new QVBoxLayout(this);

    // DPI group (6 stages)
    auto* dpiBox = new QGroupBox(TR(u"DPI Kademeleri (300 – 12000 DPI, 100 adım)"), this);
    auto* dpiGrid = new QGridLayout(dpiBox);
    dpiStageGroup_ = new QButtonGroup(this);
    dpiStageGroup_->setExclusive(true);
    static const char16_t* const kStageColorNames[kDpiStageCount] = {u"Kırmızı", u"Yeşil", u"Mavi", u"Pembe", u"Sarı", u"Turkuaz"};
    static const char* const kStageColorHex[kDpiStageCount] = {"#e53935", "#43a047", "#1e88e5", "#ec407a", "#fbc02d", "#00acc1"};
    for (size_t i = 0; i < kDpiStageCount; ++i) {
        auto* btn = new QPushButton(
            makeColorDotIcon(kStageColorHex[i]),
            TR(u"Kademe %1 (%2)").arg(i + 1).arg(TR(kStageColorNames[i])),
            dpiBox);
        btn->setCheckable(true);
        btn->setStyleSheet(QStringLiteral(
            "QPushButton { text-align: left; padding: 4px 8px; }"
            "QPushButton:checked { font-weight: bold; border: 2px solid %1; border-radius: 4px; }")
                               .arg(QLatin1String(kStageColorHex[i])));
        btn->setToolTip(TR(u"Tıklayınca fare anında bu DPI kademesine geçer."));
        dpiStageGroup_->addButton(btn, static_cast<int>(i));
        dpiStageButtons_[i] = btn;

        auto* spin = new QSpinBox(dpiBox);
        spin->setRange(300, 12000);
        spin->setSingleStep(100);
        spin->setSuffix(QStringLiteral(" DPI"));
        dpiSpins_[i] = spin;

        const int row = static_cast<int>(i / 2);
        const int col = static_cast<int>((i % 2) * 2);
        dpiGrid->addWidget(btn, row, col);
        dpiGrid->addWidget(spin, row, col + 1);

        connect(spin, qOverload<int>(&QSpinBox::valueChanged), this, [this]() {
            if (!updatingUi_) syncUiToModel();
        });
    }
    connect(dpiStageGroup_, &QButtonGroup::idClicked, this, [this](int id) {
        if (updatingUi_ || id < 0 || static_cast<size_t>(id) >= kDpiStageCount) return;
        if (model_) {
            model_->activeProfile().activeDpiStage = static_cast<uint8_t>(id);
        }
        emit activeDpiStageActivated(static_cast<uint8_t>(id));
    });
    auto* dpiNote = new QLabel(TR(u"Bir kademe düğmesine tıklayınca fare anında o DPI kademesine geçer. "
        u"Farede her kademenin ışık rengi sabittir; kullanmak istemediğin bir kademenin DPI değerini komşusuyla aynı yapabilirsin."), dpiBox);
    dpiNote->setWordWrap(true);
    dpiNote->setEnabled(false);
    dpiGrid->addWidget(dpiNote, static_cast<int>((kDpiStageCount + 1) / 2), 0, 1, 4);
    root->addWidget(dpiBox);

    // Sensor / USB / Fire group
    auto* hwBox = new QGroupBox(TR(u"Donanım Performans Ayarları"), this);
    auto* form = new QFormLayout(hwBox);

    pollingCombo_ = new QComboBox(hwBox);
    pollingCombo_->addItem(QStringLiteral("125 Hz (8 ms)"), static_cast<int>(PollingRate::Hz125));
    pollingCombo_->addItem(QStringLiteral("250 Hz (4 ms)"), static_cast<int>(PollingRate::Hz250));
    pollingCombo_->addItem(QStringLiteral("500 Hz (2 ms)"), static_cast<int>(PollingRate::Hz500));
    pollingCombo_->addItem(QStringLiteral("1000 Hz (1 ms)"), static_cast<int>(PollingRate::Hz1000));
    pollingCombo_->setToolTip(TR(u"Farenin bilgisayara saniyede kaç kez konum bildirdiği. Yüksek: daha akıcı imleç, biraz daha fazla işlemci/pil kullanımı. Oyun için 1000 Hz, günlük kullanım için 500 Hz yeterli."));
    form->addRow(TR(u"Raporlama Hızı (saniyede kaç kez konum gönderir):"), pollingCombo_);

    lodCombo_ = new QComboBox(hwBox);
    lodCombo_->addItem(TR(u"Seviye 0 (En Düşük)"), 0);
    lodCombo_->addItem(TR(u"Seviye 1 (Düşük)"), 1);
    lodCombo_->addItem(TR(u"Seviye 2 (Orta — Varsayılan)"), 2);
    lodCombo_->addItem(TR(u"Seviye 3 (Yüksek)"), 3);
    lodCombo_->setEnabled(false);
    lodCombo_->setToolTip(TR(u"Farenin yüzeyden ne kadar kaldırılınca imleci durdurduğu. Bu sürümde desteklenmiyor; ileride eklenecek."));
    form->addRow(TR(u"Kaldırma Mesafesi (LOD) — yakında:"), lodCombo_);

    fireSpeedSpin_ = new QSpinBox(hwBox);
    fireSpeedSpin_->setRange(10, 300);
    fireSpeedSpin_->setSingleStep(10);
    fireSpeedSpin_->setSuffix(QStringLiteral(" ms"));
    fireSpeedSpin_->setToolTip(TR(u"Yalnızca \"Ateş\" (hızlı tekrar tıklama) işlevi atanmış bir tuşta geçerli: tuş basılı tutulunca tıklamalar arasındaki süre. Küçük değer = daha hızlı tıklama."));
    form->addRow(TR(u"Ateş tuşu tıklama aralığı (yalnızca Ateş atanmış tuşta):"), fireSpeedSpin_);

    root->addWidget(hwBox);

    auto* note = new QLabel(
        TR(u"Not: İşaretçi hızı, ivmelenme ve tekerlek satır sayısı Linux'ta masaüstü ortamı "
                       u"(KDE Sistem Ayarları → Fare) tarafından yönetilir."),
        this);
    note->setWordWrap(true);
    note->setEnabled(false);
    root->addWidget(note);
    root->addStretch();

    connect(pollingCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) syncUiToModel();
    });
    connect(lodCombo_, &QComboBox::currentIndexChanged, this, [this]() {
        if (!updatingUi_) syncUiToModel();
    });
    connect(fireSpeedSpin_, qOverload<int>(&QSpinBox::valueChanged), this, [this]() {
        if (!updatingUi_) syncUiToModel();
    });

    reloadFromModel();
}

void PerformanceTab::reloadFromModel() {
    if (!model_) return;
    updatingUi_ = true;
    const auto& p = model_->activeProfile();

    for (size_t i = 0; i < kDpiStageCount; ++i) {
        if (p.dpiValues[i] > 0) {
            dpiSpins_[i]->setValue(std::clamp<int>(p.dpiValues[i], 300, 12000));
        }
    }
    const size_t activeStage = std::min<size_t>(p.activeDpiStage, kDpiStageCount - 1);
    if (dpiStageButtons_[activeStage]) {
        dpiStageButtons_[activeStage]->setChecked(true);
    }

    const int prIdx = pollingCombo_->findData(static_cast<int>(p.pollingRate));
    pollingCombo_->setCurrentIndex(prIdx >= 0 ? prIdx : 2);

    const int lodIdx = lodCombo_->findData(static_cast<int>(p.lod));
    lodCombo_->setCurrentIndex(lodIdx >= 0 ? lodIdx : 2);

    fireSpeedSpin_->setValue(std::clamp<int>(p.fireSpeedMs, 10, 300));
    updatingUi_ = false;
}

uint16_t PerformanceTab::dpiValue(size_t stage) const {
    if (stage >= kDpiStageCount) return 0;
    return static_cast<uint16_t>(dpiSpins_[stage]->value());
}

void PerformanceTab::setDpiStage(size_t stage, uint16_t dpi) {
    if (stage >= kDpiStageCount) return;
    dpiSpins_[stage]->setValue(std::clamp<int>(dpi, 300, 12000));
    syncUiToModel();
}

uint8_t PerformanceTab::activeDpiStage() const {
    const int id = dpiStageGroup_ ? dpiStageGroup_->checkedId() : 0;
    return (id >= 0 && static_cast<size_t>(id) < kDpiStageCount) ? static_cast<uint8_t>(id) : 0;
}

void PerformanceTab::setActiveDpiStage(uint8_t stage) {
    const size_t idx = std::min<size_t>(stage, kDpiStageCount - 1);
    updatingUi_ = true;
    if (dpiStageButtons_[idx]) {
        dpiStageButtons_[idx]->setChecked(true);
    }
    updatingUi_ = false;
    if (model_) {
        model_->activeProfile().activeDpiStage = static_cast<uint8_t>(idx);
    }
}

QPushButton* PerformanceTab::dpiStageButton(size_t stage) const {
    return stage < kDpiStageCount ? dpiStageButtons_[stage] : nullptr;
}

PollingRate PerformanceTab::pollingRate() const {
    return static_cast<PollingRate>(pollingCombo_->currentData().toInt());
}

void PerformanceTab::setPollingRate(PollingRate rate) {
    const int idx = pollingCombo_->findData(static_cast<int>(rate));
    if (idx >= 0) {
        pollingCombo_->setCurrentIndex(idx);
    }
}

uint8_t PerformanceTab::lod() const {
    return static_cast<uint8_t>(lodCombo_->currentData().toInt());
}

void PerformanceTab::setLod(uint8_t lod) {
    const int idx = lodCombo_->findData(static_cast<int>(std::min<uint8_t>(lod, 3u)));
    if (idx >= 0) {
        lodCombo_->setCurrentIndex(idx);
    }
}

uint16_t PerformanceTab::fireSpeedMs() const {
    return static_cast<uint16_t>(fireSpeedSpin_->value());
}

void PerformanceTab::setFireSpeedMs(uint16_t ms) {
    fireSpeedSpin_->setValue(std::clamp<int>(ms, 10, 300));
}

void PerformanceTab::syncUiToModel() {
    if (!model_) return;
    auto& p = model_->activeProfile();
    for (size_t i = 0; i < kDpiStageCount; ++i) {
        p.dpiValues[i] = dpiValue(i);
    }
    p.activeDpiStage = activeDpiStage();
    p.pollingRate = pollingRate();
    p.lod = lod();
    p.fireSpeedMs = fireSpeedMs();
    emit profileModified();
}

}  // namespace ms963wb
