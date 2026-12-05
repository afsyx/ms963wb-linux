// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/MacroTab.hpp"
#include "core/I18n.hpp"
#include "core/KeyCodes.hpp"
#include "core/Protocol.hpp"

#include <QApplication>
#include <QCheckBox>
#include <QComboBox>
#include <QDialog>
#include <QDialogButtonBox>
#include <QFormLayout>
#include <QGridLayout>
#include <QGroupBox>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QInputDialog>
#include <QKeyEvent>
#include <QLabel>
#include <QListWidget>
#include <QMessageBox>
#include <QMouseEvent>
#include <QProgressBar>
#include <QPushButton>
#include <QRadioButton>
#include <QSpinBox>
#include <QTableWidget>
#include <QVBoxLayout>
#include <algorithm>

namespace ms963wb {

namespace {

QString eventKindText(MacroEventKind kind) {
    switch (kind) {
        case MacroEventKind::KeyDown: return TR(u"Bas");
        case MacroEventKind::KeyUp:   return TR(u"Bırak");
        case MacroEventKind::Delay:   return TR(u"Gecikme");
    }
    return {};
}

QString eventValueText(const MacroEvent& ev) {
    if (ev.kind == MacroEventKind::Delay) {
        return QStringLiteral("%1 ms").arg(ev.value);
    }
    return KeyCodes::nameFromHid(static_cast<uint8_t>(ev.value & 0xFFu));
}

bool pickKeyEventDialog(QWidget* parent, MacroEvent& inOut) {
    QDialog dlg(parent);
    dlg.setWindowTitle(TR(u"Tuş / Fare Olayı"));
    auto* lay = new QVBoxLayout(&dlg);
    auto* form = new QFormLayout();

    auto* kindCombo = new QComboBox(&dlg);
    kindCombo->addItem(TR(u"Bas (Down)"), static_cast<uint>(MacroEventKind::KeyDown));
    kindCombo->addItem(TR(u"Bırak (Up)"), static_cast<uint>(MacroEventKind::KeyUp));
    if (inOut.kind == MacroEventKind::KeyUp) {
        kindCombo->setCurrentIndex(1);
    }

    auto* keyCombo = new QComboBox(&dlg);
    for (const auto& entry : KeyCodes::table()) {
        keyCombo->addItem(QString::fromLatin1(entry.name), static_cast<uint>(entry.hidCode));
    }
    const int kIdx = keyCombo->findData(static_cast<uint>(inOut.value));
    if (kIdx >= 0) {
        keyCombo->setCurrentIndex(kIdx);
    }

    form->addRow(TR(u"Olay Türü:"), kindCombo);
    form->addRow(TR(u"Tuş / Fare:"), keyCombo);
    lay->addLayout(form);

    auto* btns = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &dlg);
    btns->button(QDialogButtonBox::Ok)->setText(TR(u"Tamam"));
    btns->button(QDialogButtonBox::Cancel)->setText(TR(u"İptal"));
    QObject::connect(btns, &QDialogButtonBox::accepted, &dlg, &QDialog::accept);
    QObject::connect(btns, &QDialogButtonBox::rejected, &dlg, &QDialog::reject);
    lay->addWidget(btns);

    if (dlg.exec() != QDialog::Accepted) {
        return false;
    }
    inOut.kind = static_cast<MacroEventKind>(kindCombo->currentData().toUInt());
    inOut.value = keyCombo->currentData().toUInt();
    return true;
}

}  // namespace

MacroTab::MacroTab(DeviceModel* model, QWidget* parent)
    : QWidget(parent), model_(model) {
    auto* root = new QVBoxLayout(this);
    auto* split = new QHBoxLayout();
    root->addLayout(split, 1);

    // Left: Macro list
    auto* leftBox = new QGroupBox(TR(u"Makro Listesi"), this);
    auto* leftLay = new QVBoxLayout(leftBox);
    macroList_ = new QListWidget(leftBox);
    macroList_->setMinimumWidth(150);
    leftLay->addWidget(macroList_, 1);

    // 2 satır: üç düğme yan yana sol sütunu gereğinden geniş tutuyordu.
    auto* listBtnGrid = new QGridLayout();
    newBtn_ = new QPushButton(TR(u"Yeni"), leftBox);
    renameBtn_ = new QPushButton(TR(u"Adlandır"), leftBox);
    deleteBtn_ = new QPushButton(TR(u"Sil"), leftBox);
    listBtnGrid->addWidget(newBtn_, 0, 0);
    listBtnGrid->addWidget(renameBtn_, 0, 1);
    listBtnGrid->addWidget(deleteBtn_, 1, 0, 1, 2);
    leftLay->addLayout(listBtnGrid);
    split->addWidget(leftBox, 1);

    // Right: Macro editor
    auto* rightBox = new QGroupBox(TR(u"Makro Editörü"), this);
    auto* rightLay = new QVBoxLayout(rightBox);

    // İki satır: tek satırda 7 düğme pencerenin daralmasını ~650 px'te kilitliyordu.
    auto* recRow = new QHBoxLayout();
    auto* editRow = new QHBoxLayout();
    recordBtn_ = new QPushButton(TR(u"Kaydı Başlat"), rightBox);
    recordBtn_->setCheckable(true);
    addKeyBtn_ = new QPushButton(TR(u"Tuş Ekle"), rightBox);
    addDelayBtn_ = new QPushButton(TR(u"Gecikme Ekle"), rightBox);
    editEventBtn_ = new QPushButton(TR(u"Düzenle"), rightBox);
    removeEventBtn_ = new QPushButton(TR(u"Öğeyi Sil"), rightBox);
    moveUpBtn_ = new QPushButton(TR(u"Yukarı"), rightBox);
    moveDownBtn_ = new QPushButton(TR(u"Aşağı"), rightBox);
    recRow->addWidget(recordBtn_);
    recRow->addWidget(addKeyBtn_);
    recRow->addWidget(addDelayBtn_);
    editRow->addWidget(editEventBtn_);
    editRow->addWidget(removeEventBtn_);
    editRow->addWidget(moveUpBtn_);
    editRow->addWidget(moveDownBtn_);
    rightLay->addLayout(recRow);
    rightLay->addLayout(editRow);

    eventTable_ = new QTableWidget(0, 3, rightBox);
    eventTable_->setHorizontalHeaderLabels({QStringLiteral("#"), TR(u"Tür"), TR(u"Tuş / Değer")});
    eventTable_->horizontalHeader()->setStretchLastSection(true);
    eventTable_->setSelectionBehavior(QAbstractItemView::SelectRows);
    eventTable_->setSelectionMode(QAbstractItemView::SingleSelection);
    eventTable_->setEditTriggers(QAbstractItemView::NoEditTriggers);
    eventTable_->verticalHeader()->setVisible(false);
    rightLay->addWidget(eventTable_, 1);

    // Options
    ignoreDelayCheck_ = new QCheckBox(TR(u"Olaylar arası gecikmeyi yoksay"), rightBox);
    rightLay->addWidget(ignoreDelayCheck_);

    auto* loopBox = new QGroupBox(TR(u"Döngü Modu"), rightBox);
    auto* loopLay = new QGridLayout(loopBox);
    loopUntilReleaseRadio_ = new QRadioButton(TR(u"Tuş bırakılana kadar"), loopBox);
    loopUntilClickRadio_ = new QRadioButton(TR(u"Tekrar basılana kadar"), loopBox);
    loopTimesRadio_ = new QRadioButton(TR(u"Tekrar sayısı:"), loopBox);
    loopCountSpin_ = new QSpinBox(loopBox);
    loopCountSpin_->setRange(1, 0xFFFD);
    loopCountSpin_->setValue(1);
    loopLay->addWidget(loopUntilReleaseRadio_, 0, 0);
    loopLay->addWidget(loopUntilClickRadio_, 0, 1);
    loopLay->addWidget(loopTimesRadio_, 1, 0);
    loopLay->addWidget(loopCountSpin_, 1, 1, Qt::AlignLeft);
    loopLay->setColumnStretch(2, 1);
    rightLay->addWidget(loopBox);

    // Hardware slot capacity bar (71 records max)
    auto* hwRow = new QHBoxLayout();
    hwUsageLabel_ = new QLabel(TR(u"Donanım belleği: 0 / 71 kayıt"), rightBox);
    hwUsageBar_ = new QProgressBar(rightBox);
    hwUsageBar_->setRange(0, static_cast<int>(kMaxHardwareMacroRecords));
    hwUsageBar_->setValue(0);
    hwUsageBar_->setTextVisible(false);
    hwUsageBar_->setMaximumHeight(14);
    hwRow->addWidget(hwUsageLabel_);
    hwRow->addWidget(hwUsageBar_, 1);
    rightLay->addLayout(hwRow);

    auto* wirelessNote = new QLabel(
        TR(u"Not: Uzun gecikmeli donanım makroları 2.4 GHz kablosuz modda donanım kısıtı nedeniyle kararsız olabilir; kablolu USB bağlantısında tutarlı çalışır."),
        rightBox);
    wirelessNote->setWordWrap(true);
    wirelessNote->setEnabled(false);
    rightLay->addWidget(wirelessNote);

    split->addWidget(rightBox, 2);

    noticeLabel_ = new QLabel(this);
    noticeLabel_->setWordWrap(true);
    noticeLabel_->setVisible(false);
    root->addWidget(noticeLabel_);

    connect(macroList_, &QListWidget::currentRowChanged, this, &MacroTab::onMacroSelectionChanged);
    connect(newBtn_, &QPushButton::clicked, this, &MacroTab::onNewMacroClicked);
    connect(renameBtn_, &QPushButton::clicked, this, &MacroTab::onRenameMacroClicked);
    connect(deleteBtn_, &QPushButton::clicked, this, &MacroTab::onDeleteMacroClicked);
    connect(recordBtn_, &QPushButton::clicked, this, &MacroTab::onToggleRecordClicked);
    connect(addKeyBtn_, &QPushButton::clicked, this, &MacroTab::onAddKeyClicked);
    connect(addDelayBtn_, &QPushButton::clicked, this, &MacroTab::onAddDelayClicked);
    connect(editEventBtn_, &QPushButton::clicked, this, &MacroTab::onEditEventClicked);
    connect(removeEventBtn_, &QPushButton::clicked, this, &MacroTab::onRemoveEventClicked);
    connect(moveUpBtn_, &QPushButton::clicked, this, &MacroTab::onMoveUpClicked);
    connect(moveDownBtn_, &QPushButton::clicked, this, &MacroTab::onMoveDownClicked);
    connect(ignoreDelayCheck_, &QCheckBox::toggled, this, &MacroTab::onOptionsChanged);
    connect(loopUntilReleaseRadio_, &QRadioButton::toggled, this, &MacroTab::onOptionsChanged);
    connect(loopUntilClickRadio_, &QRadioButton::toggled, this, &MacroTab::onOptionsChanged);
    connect(loopTimesRadio_, &QRadioButton::toggled, this, &MacroTab::onOptionsChanged);
    connect(loopCountSpin_, qOverload<int>(&QSpinBox::valueChanged), this, &MacroTab::onOptionsChanged);

    reloadFromModel();
}

MacroTab::~MacroTab() {
    if (recording_) {
        stopRecording();
    }
}

void MacroTab::reloadFromModel() {
    updatingUi_ = true;
    macroList_->clear();
    int selectRow = -1;
    if (model_) {
        const auto& macros = model_->macros();
        for (size_t i = 0; i < macros.size(); ++i) {
            auto* item = new QListWidgetItem(macros[i].name, macroList_);
            item->setData(Qt::UserRole, static_cast<uint>(macros[i].id));
            if (macros[i].id == selectedMacroId_) {
                selectRow = static_cast<int>(i);
            }
        }
        if (selectRow < 0 && !macros.empty()) {
            selectRow = 0;
            selectedMacroId_ = macros[0].id;
        }
    }
    updatingUi_ = false;
    if (selectRow >= 0) {
        macroList_->setCurrentRow(selectRow);
    } else {
        selectedMacroId_ = 0;
    }
    refreshEventTable();
    updateEditorEnabled();
}

uint32_t MacroTab::createMacro(const QString& name) {
    if (!model_) return 0;
    MacroDefinition m;
    m.name = name.trimmed().isEmpty() ? TR(u"Yeni Makro") : name.trimmed();
    m.loopMode = MacroLoopMode::LoopTimes;
    m.loopCount = 1;
    const uint32_t id = model_->addMacro(std::move(m));
    selectedMacroId_ = id;
    reloadFromModel();
    emit macrosChanged();
    return id;
}

bool MacroTab::deleteSelectedMacro() {
    if (!model_ || selectedMacroId_ == 0) return false;
    if (recording_) stopRecording();
    const ValidationResult vr = model_->removeMacro(selectedMacroId_);
    if (!vr.ok) {
        showNotice(vr.error, true);
        if (interactiveDialogs_) {
            QMessageBox::warning(this, TR(u"Makro Silinemedi"), vr.error);
        }
        return false;
    }
    selectedMacroId_ = 0;
    noticeLabel_->setVisible(false);
    reloadFromModel();
    emit macrosChanged();
    return true;
}

void MacroTab::appendEvent(const MacroEvent& ev) {
    const auto* cur = currentMacroConst();
    if (!cur || !model_) return;
    MacroDefinition updated = *cur;
    updated.events.push_back(ev);
    model_->updateMacro(updated);
    refreshEventTable();
    emit macrosChanged();
}

size_t MacroTab::currentHardwareRecordCount() const {
    const auto* m = currentMacroConst();
    if (!m) return 0;
    size_t count = 0;
    Protocol::encodeMacro(0, *m, &count);
    return count;
}

void MacroTab::startRecording() {
    if (recording_ || !currentMacroConst()) {
        recordBtn_->setChecked(false);
        return;
    }
    recording_ = true;
    hasLastRecordTime_ = false;
    recordBtn_->setChecked(true);
    recordBtn_->setText(TR(u"Kaydı Durdur"));
    showNotice(TR(u"Kayıt aktif: Klavye ve fare tuşları kaydediliyor. Bitirmek için 'Kaydı Durdur' düğmesine tıklayın."), false);
    if (qApp) {
        qApp->installEventFilter(this);
    }
    updateEditorEnabled();
}

void MacroTab::stopRecording() {
    if (!recording_) return;
    recording_ = false;
    hasLastRecordTime_ = false;
    if (qApp) {
        qApp->removeEventFilter(this);
    }
    recordBtn_->setChecked(false);
    recordBtn_->setText(TR(u"Kaydı Başlat"));
    noticeLabel_->setVisible(false);
    updateEditorEnabled();
    emit macrosChanged();
}

bool MacroTab::eventFilter(QObject* watched, QEvent* event) {
    if (!recording_ || !currentMacroConst()) {
        return QWidget::eventFilter(watched, event);
    }

    // Do not record clicks on the Stop Recording button itself
    if (watched == recordBtn_) {
        return QWidget::eventFilter(watched, event);
    }

    auto recordWithDelay = [this](MacroEventKind kind, uint8_t hidCode) {
        const auto* cur = currentMacroConst();
        if (!cur || !model_) return;
        MacroDefinition updated = *cur;
        if (hasLastRecordTime_ && !updated.ignoreDelay) {
            const qint64 elapsed = recordTimer_.restart();
            if (elapsed > 0) {
                updated.events.push_back({MacroEventKind::Delay, static_cast<uint32_t>(std::min<qint64>(elapsed, 6553500))});
            }
        } else {
            recordTimer_.start();
            hasLastRecordTime_ = true;
        }
        updated.events.push_back({kind, hidCode});
        model_->updateMacro(updated);
        refreshEventTable();
    };

    if (event->type() == QEvent::KeyPress || event->type() == QEvent::KeyRelease) {
        auto* ke = static_cast<QKeyEvent*>(event);
        if (ke->isAutoRepeat()) {
            return true;
        }
        if (const auto hid = KeyCodes::hidFromQtKey(ke->key())) {
            recordWithDelay(event->type() == QEvent::KeyPress ? MacroEventKind::KeyDown : MacroEventKind::KeyUp, *hid);
            return true;
        }
    } else if (event->type() == QEvent::MouseButtonPress || event->type() == QEvent::MouseButtonRelease) {
        auto* me = static_cast<QMouseEvent*>(event);
        uint8_t hid = 0;
        if (me->button() == Qt::LeftButton) hid = 0xF0;
        else if (me->button() == Qt::RightButton) hid = 0xF1;
        else if (me->button() == Qt::MiddleButton) hid = 0xF2;
        if (hid != 0) {
            recordWithDelay(event->type() == QEvent::MouseButtonPress ? MacroEventKind::KeyDown : MacroEventKind::KeyUp, hid);
            return true;
        }
    }

    return QWidget::eventFilter(watched, event);
}

const MacroDefinition* MacroTab::currentMacroConst() const {
    if (!model_ || selectedMacroId_ == 0) return nullptr;
    for (const auto& m : model_->macros()) {
        if (m.id == selectedMacroId_) {
            return &m;
        }
    }
    return nullptr;
}

void MacroTab::onMacroSelectionChanged(int row) {
    if (updatingUi_) return;
    if (recording_) stopRecording();
    if (row < 0 || !macroList_->item(row)) {
        selectedMacroId_ = 0;
    } else {
        selectedMacroId_ = macroList_->item(row)->data(Qt::UserRole).toUInt();
    }
    refreshEventTable();
    updateEditorEnabled();
}

void MacroTab::onNewMacroClicked() {
    const QString defaultName = TR(u"Makro %1").arg(model_ ? model_->macros().size() + 1 : 1);
    QString name = defaultName;
    if (interactiveDialogs_) {
        bool ok = false;
        name = QInputDialog::getText(this, TR(u"Yeni Makro"), TR(u"Makro adı:"),
                                     QLineEdit::Normal, defaultName, &ok);
        if (!ok || name.trimmed().isEmpty()) {
            return;
        }
    }
    createMacro(name);
}

void MacroTab::onRenameMacroClicked() {
    const auto* cur = currentMacroConst();
    if (!cur || !model_) return;
    bool ok = false;
    const QString name = QInputDialog::getText(this, TR(u"Makroyu Yeniden Adlandır"),
                                               TR(u"Yeni ad:"), QLineEdit::Normal, cur->name, &ok);
    if (!ok || name.trimmed().isEmpty()) return;
    MacroDefinition updated = *cur;
    updated.name = name.trimmed();
    model_->updateMacro(updated);
    reloadFromModel();
    emit macrosChanged();
}

void MacroTab::onDeleteMacroClicked() {
    deleteSelectedMacro();
}

void MacroTab::onToggleRecordClicked() {
    if (recordBtn_->isChecked()) {
        startRecording();
    } else {
        stopRecording();
    }
}

void MacroTab::onAddKeyClicked() {
    const auto* cur = currentMacroConst();
    if (!cur || !model_) return;
    MacroEvent ev{MacroEventKind::KeyDown, 0x04};
    if (!pickKeyEventDialog(this, ev)) return;
    MacroDefinition updated = *cur;
    updated.events.push_back(ev);
    model_->updateMacro(updated);
    refreshEventTable();
    emit macrosChanged();
}

void MacroTab::onAddDelayClicked() {
    const auto* cur = currentMacroConst();
    if (!cur || !model_) return;
    bool ok = false;
    const int ms = QInputDialog::getInt(this, TR(u"Gecikme Ekle"),
                                        TR(u"Gecikme süresi (ms):"), 50, 0, 6553500, 5, &ok);
    if (!ok) return;
    MacroDefinition updated = *cur;
    updated.events.push_back({MacroEventKind::Delay, static_cast<uint32_t>(ms)});
    model_->updateMacro(updated);
    refreshEventTable();
    emit macrosChanged();
}

void MacroTab::onEditEventClicked() {
    const auto* cur = currentMacroConst();
    const int row = eventTable_->currentRow();
    if (!cur || !model_ || row < 0 || static_cast<size_t>(row) >= cur->events.size()) return;
    MacroDefinition updated = *cur;
    auto& ev = updated.events[static_cast<size_t>(row)];
    if (ev.kind == MacroEventKind::Delay) {
        bool ok = false;
        const int ms = QInputDialog::getInt(this, TR(u"Gecikmeyi Düzenle"),
                                            TR(u"Gecikme süresi (ms):"),
                                            static_cast<int>(ev.value), 0, 6553500, 5, &ok);
        if (!ok) return;
        ev.value = static_cast<uint32_t>(ms);
    } else {
        if (!pickKeyEventDialog(this, ev)) return;
    }
    model_->updateMacro(updated);
    refreshEventTable();
    eventTable_->selectRow(row);
    emit macrosChanged();
}

void MacroTab::onRemoveEventClicked() {
    const auto* cur = currentMacroConst();
    const int row = eventTable_->currentRow();
    if (!cur || !model_ || row < 0 || static_cast<size_t>(row) >= cur->events.size()) return;
    MacroDefinition updated = *cur;
    updated.events.erase(updated.events.begin() + row);
    model_->updateMacro(updated);
    refreshEventTable();
    emit macrosChanged();
}

void MacroTab::onMoveUpClicked() {
    const auto* cur = currentMacroConst();
    const int row = eventTable_->currentRow();
    if (!cur || !model_ || row <= 0 || static_cast<size_t>(row) >= cur->events.size()) return;
    MacroDefinition updated = *cur;
    std::swap(updated.events[static_cast<size_t>(row)], updated.events[static_cast<size_t>(row - 1)]);
    model_->updateMacro(updated);
    refreshEventTable();
    eventTable_->selectRow(row - 1);
    emit macrosChanged();
}

void MacroTab::onMoveDownClicked() {
    const auto* cur = currentMacroConst();
    const int row = eventTable_->currentRow();
    if (!cur || !model_ || row < 0 || static_cast<size_t>(row + 1) >= cur->events.size()) return;
    MacroDefinition updated = *cur;
    std::swap(updated.events[static_cast<size_t>(row)], updated.events[static_cast<size_t>(row + 1)]);
    model_->updateMacro(updated);
    refreshEventTable();
    eventTable_->selectRow(row + 1);
    emit macrosChanged();
}

void MacroTab::onOptionsChanged() {
    if (updatingUi_) return;
    const auto* cur = currentMacroConst();
    if (!cur || !model_) return;
    MacroDefinition updated = *cur;
    updated.ignoreDelay = ignoreDelayCheck_->isChecked();
    if (loopUntilReleaseRadio_->isChecked()) updated.loopMode = MacroLoopMode::CycleUntilReleased;
    else if (loopUntilClickRadio_->isChecked()) updated.loopMode = MacroLoopMode::RunUntilClick;
    else updated.loopMode = MacroLoopMode::LoopTimes;
    updated.loopCount = static_cast<uint16_t>(loopCountSpin_->value());
    loopCountSpin_->setEnabled(loopTimesRadio_->isChecked());
    model_->updateMacro(updated);
    refreshHardwareUsage();
    emit macrosChanged();
}

void MacroTab::refreshEventTable() {
    updatingUi_ = true;
    eventTable_->setRowCount(0);
    const auto* cur = currentMacroConst();
    if (cur) {
        eventTable_->setRowCount(static_cast<int>(cur->events.size()));
        for (size_t i = 0; i < cur->events.size(); ++i) {
            const auto& ev = cur->events[i];
            eventTable_->setItem(static_cast<int>(i), 0, new QTableWidgetItem(QString::number(i + 1)));
            eventTable_->setItem(static_cast<int>(i), 1, new QTableWidgetItem(eventKindText(ev.kind)));
            eventTable_->setItem(static_cast<int>(i), 2, new QTableWidgetItem(eventValueText(ev)));
        }
        ignoreDelayCheck_->setChecked(cur->ignoreDelay);
        loopUntilReleaseRadio_->setChecked(cur->loopMode == MacroLoopMode::CycleUntilReleased);
        loopUntilClickRadio_->setChecked(cur->loopMode == MacroLoopMode::RunUntilClick);
        loopTimesRadio_->setChecked(cur->loopMode == MacroLoopMode::LoopTimes);
        loopCountSpin_->setValue(cur->loopCount);
        loopCountSpin_->setEnabled(cur->loopMode == MacroLoopMode::LoopTimes);
    }
    updatingUi_ = false;
    refreshHardwareUsage();
}

void MacroTab::refreshHardwareUsage() {
    const auto* cur = currentMacroConst();
    if (!cur) {
        hwUsageBar_->setValue(0);
        hwUsageLabel_->setText(TR(u"Donanım belleği: 0 / 71 kayıt"));
        return;
    }
    size_t used = 0;
    Protocol::encodeMacro(0, *cur, &used);
    hwUsageBar_->setValue(static_cast<int>(std::min(used, kMaxHardwareMacroRecords)));

    // Count total key events to warn if hardware limit (71 records) will truncate events
    size_t keyEvents = 0;
    for (const auto& ev : cur->events) {
        if (ev.kind == MacroEventKind::KeyDown || ev.kind == MacroEventKind::KeyUp) {
            ++keyEvents;
        }
    }
    if (keyEvents > kMaxHardwareMacroRecords) {
        hwUsageLabel_->setText(
            TR(u"Donanım belleği: %1 / 71 kayıt (Uyarı: %2 tuş olayı, fazlası kırpılır!)")
                .arg(used)
                .arg(keyEvents));
    } else {
        hwUsageLabel_->setText(TR(u"Donanım belleği: %1 / 71 kayıt").arg(used));
    }
}

void MacroTab::updateEditorEnabled() {
    const bool hasMacro = (currentMacroConst() != nullptr);
    renameBtn_->setEnabled(hasMacro && !recording_);
    deleteBtn_->setEnabled(hasMacro && !recording_);
    recordBtn_->setEnabled(hasMacro);
    addKeyBtn_->setEnabled(hasMacro && !recording_);
    addDelayBtn_->setEnabled(hasMacro && !recording_);
    editEventBtn_->setEnabled(hasMacro && !recording_);
    removeEventBtn_->setEnabled(hasMacro && !recording_);
    moveUpBtn_->setEnabled(hasMacro && !recording_);
    moveDownBtn_->setEnabled(hasMacro && !recording_);
    ignoreDelayCheck_->setEnabled(hasMacro && !recording_);
    loopUntilReleaseRadio_->setEnabled(hasMacro && !recording_);
    loopUntilClickRadio_->setEnabled(hasMacro && !recording_);
    loopTimesRadio_->setEnabled(hasMacro && !recording_);
    loopCountSpin_->setEnabled(hasMacro && !recording_ && loopTimesRadio_->isChecked());
}

void MacroTab::showNotice(const QString& msg, bool isWarning) {
    lastStatusMessage_ = msg;
    noticeLabel_->setText(msg);
    if (isWarning) {
        noticeLabel_->setStyleSheet(
            QStringLiteral("QLabel { color: #b71c1c; background: #ffebee; border: 1px solid #ef9a9a; "
                           "padding: 6px; border-radius: 4px; }"));
    } else {
        noticeLabel_->setStyleSheet(
            QStringLiteral("QLabel { color: #0d47a1; background: #e3f2fd; border: 1px solid #90caf9; "
                           "padding: 6px; border-radius: 4px; }"));
    }
    noticeLabel_->setVisible(true);
}

}  // namespace ms963wb
