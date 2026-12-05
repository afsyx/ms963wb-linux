// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/ServicesTab.hpp"
#include "core/DeviceModel.hpp"
#include "core/I18n.hpp"
#include "ui/HelpButton.hpp"
#include "ui/HoldService.hpp"

#include <QCheckBox>
#include <QGroupBox>
#include <QMessageBox>
#include <QSignalBlocker>
#include <QVBoxLayout>

namespace ms963wb {

ServicesTab::ServicesTab(DeviceModel* model, QWidget* parent)
    : QWidget(parent), model_(model) {
    auto* root = new QVBoxLayout(this);
    auto* box = new QGroupBox(TR(u"Arka plan servisleri (systemd)"), this);
    auto* lay = new QVBoxLayout(box);

    holdServiceCheck_ = new QCheckBox(
        TR(u"Klavye tuşlarında gerçek basılı tutma (havit-hold systemd servisi)"), box);
    holdServiceCheck_->setChecked(true);
    lay->addWidget(withHelp(holdServiceCheck_,
        TR(u"İşaretliyken klavye atanan tuşlar basılı tutulduğunda tuş basılı kalır. "
           u"Kapatılırsa atama doğrudan fareye yazılır (tek vuruş)."),
        box, true));

    bounceCheck_ = new QCheckBox(
        TR(u"Orta tuşun kendiliğinden çift basmasını engelle (havit-bounce systemd servisi)"), box);
    bounceCheck_->setChecked(HoldService::bounceEnabled());
    lay->addWidget(withHelp(bounceCheck_,
        TR(u"Yalnızca orta tuşu etkiler. Eskimiş ya da hatalı üretilmiş bir orta tuş, bırakıldıktan birkaç milisaniye sonra kendiliğinden "
           u"ikinci bir basış sinyali gönderebilir; tek tıklama çift algılanır. Bu filtre bırakmayı izleyen 40 ms "
           u"içindeki basışları yok sayar. Bu süre bilinçli bir tıklama için fazla kısa olduğundan yalnızca bu fiziksel "
           u"tekrarı engeller, normal kullanımı etkilemez."),
        box, true));

    root->addWidget(box);
    root->addStretch();

    connect(holdServiceCheck_, &QCheckBox::toggled, this, [this](bool checked) {
        if (updatingUi_ || !model_) return;
        model_->setUseHoldService(checked);
        emit profileModified();
    });
    connect(bounceCheck_, &QCheckBox::toggled, this, [this](bool checked) {
        if (updatingUi_) return;
        QString msg;
        if (!HoldService::setBounce(checked, &msg)) {
            QMessageBox::warning(this, TR(u"Orta tuş filtresi"), msg);
            const QSignalBlocker block(bounceCheck_);
            bounceCheck_->setChecked(HoldService::bounceEnabled());
        }
    });

    reloadFromModel();
}

void ServicesTab::reloadFromModel() {
    if (!model_) return;
    updatingUi_ = true;
    holdServiceCheck_->setChecked(model_->useHoldService());
    updatingUi_ = false;
}

bool ServicesTab::useHoldService() const {
    return holdServiceCheck_->isChecked();
}

void ServicesTab::setUseHoldService(bool enabled) {
    holdServiceCheck_->setChecked(enabled);
    if (model_) model_->setUseHoldService(enabled);
}

}  // namespace ms963wb
