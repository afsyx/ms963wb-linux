// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/MainWindow.hpp"
#include "core/I18n.hpp"
#include "core/HidApiTransport.hpp"
#include "core/HoldMap.hpp"
#include "core/Protocol.hpp"
#include "ui/ButtonsTab.hpp"
#include "ui/HoldService.hpp"
#include "ui/ServicesTab.hpp"
#include "ui/SelfInstall.hpp"
#include "ui/LedTab.hpp"
#include "ui/MacroTab.hpp"
#include "ui/PerformanceTab.hpp"

#include <QAction>
#include <QActionGroup>
#include <QApplication>
#include <QClipboard>
#include <QCloseEvent>
#include <QCoreApplication>
#include <QDateTime>
#include <QFileInfo>
#include <QTimer>
#include <QComboBox>
#include <QDir>
#include <QFileDialog>
#include <QHBoxLayout>
#include <QLabel>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMetaObject>
#include <QPushButton>
#include <QSettings>
#include <QStatusBar>
#include <QStyle>
#include <QScrollArea>
#include <QTabWidget>
#include <QThread>
#include <QVBoxLayout>
#include <algorithm>

namespace ms963wb {

namespace {

constexpr auto kUdevInstallCmd =
    "sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && "
    "sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw";

}  // namespace

MainWindow::MainWindow(const QString& configDir,
                       std::unique_ptr<HidTransport> transport,
                       QWidget* parent)
    : QMainWindow(parent),
      configDir_(configDir),
      transport_(transport ? std::move(transport) : std::make_unique<HidApiTransport>()) {
    setWindowTitle(TR(u"Havit MS963WB Kontrol Merkezi"));
    resize(900, 590);

    QString loadErr;
    ConfigStorage::loadWorkspace(configDir_, model_, &loadErr);
    setupMenus();
    QTimer::singleShot(600, this, &MainWindow::promptSelfInstall);

    auto* central = new QWidget(this);
    auto* root = new QVBoxLayout(central);

    // Top profile bar
    auto* topBar = new QHBoxLayout();
    topBar->addWidget(new QLabel(TR(u"Aktif Profil:"), central));
    profileCombo_ = new QComboBox(central);
    for (size_t i = 0; i < kProfileCount; ++i) {
        profileCombo_->addItem(TR(u"Profil %1").arg(i + 1));
    }
    profileCombo_->setCurrentIndex(static_cast<int>(model_.activeProfileIndex()));
    topBar->addWidget(profileCombo_);

    syncBtn_ = new QPushButton(TR(u"Cihazdan Oku"), central);
    resetBtn_ = new QPushButton(TR(u"Varsayılana Sıfırla"), central);
    applyBtn_ = new QPushButton(TR(u"Uygula"), central);
    applyBtn_->setDefault(true);
    topBar->addStretch();
    topBar->addWidget(syncBtn_);
    topBar->addWidget(resetBtn_);
    topBar->addWidget(applyBtn_);
    root->addLayout(topBar);

    // Tabs
    tabs_ = new QTabWidget(central);
    buttonsTab_ = new ButtonsTab(&model_, tabs_);
    macroTab_ = new MacroTab(&model_, tabs_);
    performanceTab_ = new PerformanceTab(&model_, tabs_);
    ledTab_ = new LedTab(&model_, tabs_);
    servicesTab_ = new ServicesTab(&model_, tabs_);
    const std::pair<QWidget*, QString> pages[] = {
        {buttonsTab_, TR(u"Tuşlar")}, {macroTab_, TR(u"Makro")}, {performanceTab_, TR(u"Performans")},
        {ledTab_, QStringLiteral("LED")}, {servicesTab_, TR(u"Servisler")}};
    for (const auto& [page, title] : pages) {
        // Açılır listelerin içerikten hesaplanan minimumu en uzun seçenek kadar olup pencerenin daralmasını
        // engelliyordu. Açık bir minimum (~14 karakter) verilince yerleşim onu kullanır; normal boyuttaki
        // genişlik (sizeHint) değişmez.
        for (auto* combo : page->findChildren<QComboBox*>()) {
            combo->setMinimumWidth(combo->fontMetrics().averageCharWidth() * 14 + 40);
        }
        // Dikey kaydırma: pencere içerikten kısa olunca sekme kayar, böylece pencere dikeyde serbestçe
        // küçülebilir. Yatay kaydırma kapalı; genişlik alt sınırı sayfanın kendi minimumu kalır.
        auto* scroll = new QScrollArea(tabs_);
        scroll->setWidgetResizable(true);
        scroll->setFrameShape(QFrame::NoFrame);
        scroll->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        scroll->setWidget(page);
        scroll->setMinimumWidth(page->minimumSizeHint().width() +
                                scroll->style()->pixelMetric(QStyle::PM_ScrollBarExtent));
        tabs_->addTab(scroll, title);
    }

    root->addWidget(tabs_, 1);
    setCentralWidget(central);

    // Status bar
    statusDeviceLabel_ = new QLabel(this);
    copyUdevBtn_ = new QPushButton(TR(u"udev Komutunu Kopyala"), this);
    copyUdevBtn_->setVisible(false);
    refreshDevBtn_ = new QPushButton(TR(u"Yenile"), this);
    statusBar()->addWidget(statusDeviceLabel_, 1);
    statusBar()->addPermanentWidget(copyUdevBtn_);
    statusBar()->addPermanentWidget(refreshDevBtn_);

    connect(profileCombo_, &QComboBox::currentIndexChanged, this, &MainWindow::onProfileChanged);
    connect(syncBtn_, &QPushButton::clicked, this, &MainWindow::syncFromDevice);
    connect(resetBtn_, &QPushButton::clicked, this, &MainWindow::onResetProfileClicked);
    connect(applyBtn_, &QPushButton::clicked, this, &MainWindow::applyCurrentProfile);
    connect(copyUdevBtn_, &QPushButton::clicked, this, &MainWindow::onCopyUdevCommandClicked);
    connect(refreshDevBtn_, &QPushButton::clicked, this, &MainWindow::refreshDeviceStatus);

    connect(macroTab_, &MacroTab::macrosChanged, buttonsTab_, &ButtonsTab::refreshMacroList);
    connect(macroTab_, &MacroTab::macrosChanged, this, [this]() { keyMapDirty_ = true; });
    connect(buttonsTab_, &ButtonsTab::profileModified, this, [this]() { keyMapDirty_ = true; });
    connect(servicesTab_, &ServicesTab::profileModified, this, [this]() { keyMapDirty_ = true; });
    connect(buttonsTab_, &ButtonsTab::validationChanged, this, [this](bool valid) {
        applyBtn_->setEnabled(valid && !workerBusy_);
    });
    connect(performanceTab_, &PerformanceTab::activeDpiStageActivated, this, [this](uint8_t) {
        applyProfileNow(false);
    });

    refreshDeviceStatus();
    if (!loadErr.isEmpty()) {
        statusBar()->showMessage(TR(u"Uyarı: %1").arg(loadErr), 5000);
    }

    pollTimer_ = new QTimer(this);
    pollTimer_->setInterval(3000);
    connect(pollTimer_, &QTimer::timeout, this, &MainWindow::pollDeviceStatusOnce);
    if (dynamic_cast<HidApiTransport*>(transport_.get()) != nullptr) {
        pollTimer_->start();
        if (deviceDetected_ && deviceAccessible_) {
            QTimer::singleShot(0, this, [this]() { syncFromDeviceInternal(true); });
        }
    }
}

MainWindow::~MainWindow() {
    if (activeWorker_) {
        activeWorker_->wait(5000);
    }
}

void MainWindow::setupMenus() {
    auto* fileMenu = menuBar()->addMenu(TR(u"&Dosya"));
    auto* importProfAct = fileMenu->addAction(TR(u"Profil İçe Aktar (.ini)..."));
    auto* exportProfAct = fileMenu->addAction(TR(u"Profil Dışa Aktar (.ini)..."));
    fileMenu->addSeparator();

    // Dil seçimi: iki dilli etiket (hangi dilde olursa olsun anlaşılır); değişiklik yeniden başlatınca geçerli olur.
    auto* settingsMenu = menuBar()->addMenu(TR(u"&Ayarlar"));
    auto* langMenu = settingsMenu->addMenu(QStringLiteral("Dil / Language"));
    auto* langGroup = new QActionGroup(this);
    const struct { Language lang; const char* code; const char16_t* label; } langs[] = {
        {Language::Turkish, "tr", u"Türkçe"},
        {Language::English, "en", u"English"},
    };
    for (const auto& l : langs) {
        auto* act = langMenu->addAction(QString::fromUtf16(l.label));
        act->setCheckable(true);
        act->setChecked(language() == l.lang);
        langGroup->addAction(act);
        connect(act, &QAction::triggered, this, [this, lang = l.lang, code = QString::fromLatin1(l.code)]() {
            QDir dir(configDir_);
            if (!dir.exists()) dir.mkpath(QStringLiteral("."));
            QSettings st(dir.filePath(QStringLiteral("state.ini")), QSettings::IniFormat);
            st.setValue(QStringLiteral("Language"), code);
            st.sync();
            if (lang == language()) return;
            QMessageBox::information(
                this, QStringLiteral("Dil / Language"),
                QStringLiteral("Dil değişikliği uygulamayı yeniden başlatınca geçerli olur / "
                               "Restart the app to apply the language change."));
        });
    }
    settingsMenu->addSeparator();
    auto* installAct = settingsMenu->addAction(TR(u"Sisteme ekle / güncelle"));
    auto* uninstallAct = settingsMenu->addAction(TR(u"Sistemden kaldır..."));
    const bool isAppImage = SelfInstall::state(QCoreApplication::applicationVersion()) != SelfInstall::State::NotAppImage;
    installAct->setEnabled(isAppImage);
    uninstallAct->setEnabled(QFileInfo::exists(SelfInstall::installedPath()));
    connect(installAct, &QAction::triggered, this, &MainWindow::onInstallClicked);
    connect(uninstallAct, &QAction::triggered, this, &MainWindow::onUninstallClicked);
    auto* aboutAct = fileMenu->addAction(TR(u"Hakkında..."));
    fileMenu->addSeparator();
    auto* quitAct = fileMenu->addAction(TR(u"Çıkış"));

    connect(importProfAct, &QAction::triggered, this, &MainWindow::onImportProfileClicked);
    connect(exportProfAct, &QAction::triggered, this, &MainWindow::onExportProfileClicked);
    connect(aboutAct, &QAction::triggered, this, &MainWindow::onAboutClicked);
    connect(quitAct, &QAction::triggered, this, &QWidget::close);
}

void MainWindow::closeEvent(QCloseEvent* event) {
    if (activeWorker_ && activeWorker_->isRunning()) {
        statusBar()->showMessage(TR(u"Devam eden donanım işlemi bekleniyor..."));
        activeWorker_->wait(5000);
    }
    event->accept();
}

void MainWindow::setControlsBusy(bool busy) {
    workerBusy_ = busy;
    applyBtn_->setEnabled(!busy && buttonsTab_->isProfileValid());
    syncBtn_->setEnabled(!busy);
    resetBtn_->setEnabled(!busy);
    profileCombo_->setEnabled(!busy);
}

QString MainWindow::deviceStatusText() const {
    return statusDeviceLabel_->text();
}

void MainWindow::refreshDeviceStatus() {
    deviceDetected_ = false;
    deviceAccessible_ = false;
    QString foundSummary;

    if (transport_) {
        const auto devs = transport_->enumerate();
        for (const auto& d : devs) {
            if (d.usagePage == kConfigUsagePage || d.interfaceNumber == 1) {
                deviceDetected_ = true;
                deviceAccessible_ = d.accessible;
                foundSummary = QStringLiteral("%1 (%2:%3) — %4")
                                   .arg(d.productName.isEmpty() ? QStringLiteral("MS963WB") : d.productName)
                                   .arg(d.vendorId, 4, 16, QLatin1Char('0'))
                                   .arg(d.productId, 4, 16, QLatin1Char('0'))
                                   .arg(d.path);
                break;
            }
        }
    }

    if (deviceDetected_ && deviceAccessible_) {
        statusDeviceLabel_->setText(TR(u"Bağlı: %1 (Erişilebilir)").arg(foundSummary));
        copyUdevBtn_->setVisible(false);
    } else if (deviceDetected_ && !deviceAccessible_) {
        statusDeviceLabel_->setText(
            TR(u"Cihaz bulundu: %1 — /dev/hidraw izni yok (udev kuralı gerekli)").arg(foundSummary));
        copyUdevBtn_->setVisible(true);
    } else {
        statusDeviceLabel_->setText(
            TR(u"Cihaz bağlı değil (248a:5b49 / 248a:5b4a) — değişiklikler yerel olarak kaydedilir"));
        copyUdevBtn_->setVisible(false);
    }
}

void MainWindow::applyCurrentProfile() {
    applyProfileNow(true);
}

void MainWindow::applyProfileNow(bool includeKeyMap) {
    if (workerBusy_ || activeWorker_ != nullptr) {
        if (!includeKeyMap) {
            pendingQuickApply_ = true;
        }
        return;
    }
    if (macroTab_->isRecording()) {
        macroTab_->stopRecording();
    }

    const ValidationResult vr = DeviceModel::validateProfile(model_.activeProfile());
    if (!vr.ok) {
        statusBar()->showMessage(vr.error, 5000);
        emit applyFinished(false, vr.error);
        return;
    }

    QString saveErr;
    if (!ConfigStorage::saveWorkspace(configDir_, model_, &saveErr)) {
        statusBar()->showMessage(TR(u"Yerel kayıt hatası: %1").arg(saveErr), 5000);
        emit applyFinished(false, saveErr);
        return;
    }

    if (includeKeyMap) {
        // İşaretliyken klavye atanan düğmeler gerçek "basılı tutma" için yardımcıya devredilir;
        // kapalıyken hold.ini boşaltılıp varsa çalışan servis durdurulur ve atama doğrudan fareye yazılır.
        QString holdMsg;
        const bool holdOk = model_.useHoldService()
                                ? HoldService::sync(configDir_, HoldMap::fromProfile(model_.activeProfile()), &holdMsg)
                                : HoldService::disable(configDir_, &holdMsg);
        if (!holdOk && !holdMsg.isEmpty()) {
            statusBar()->showMessage(holdMsg, 8000);
        }
    }

    refreshDeviceStatus();
    if (!deviceDetected_ || !deviceAccessible_) {
        const QString msg = deviceDetected_
                                ? TR(u"Ayarlar yerel olarak kaydedildi (udev izni olmadığı için cihaza yazılmadı).")
                                : TR(u"Ayarlar yerel olarak kaydedildi (cihaz bağlı değil).");
        statusBar()->showMessage(msg, 5000);
        emit applyFinished(false, msg);
        return;
    }

    setControlsBusy(true);
    statusBar()->showMessage(TR(u"Ayarlar fareye yazılıyor..."));

    const MouseProfile profileCopy =
        model_.useHoldService() ? HoldMap::firmwareProfile(model_.activeProfile())
                                : model_.activeProfile();
    const std::vector<MacroDefinition> macrosCopy = model_.macros();
    const bool sendKeyMap = includeKeyMap && keyMapDirty_;
    HidTransport* rawTransport = transport_.get();

    QThread* worker = QThread::create([this, rawTransport, profileCopy, macrosCopy, sendKeyMap]() {
        bool ok = false;
        QString err;
        // Tuş haritası/makro (çıkış raporu) yazımı gerekiyorsa, çıkış raporlarını kontrol
        // aktarımıyla gönderebilen taşıyıcıyı dene (dongle dahil gerekli); yoksa normal yola düş.
        std::unique_ptr<HidTransport> session = sendKeyMap ? rawTransport->createWriteSessionTransport() : nullptr;
        bool usedSession = false;
        if (session) {
            rawTransport->close();  // hidraw tutamacı arayüz ayrılırken geçersiz kalır
            if (session->openFirstSupported()) {
                usedSession = true;
                ok = Protocol::applyProfile(*session, profileCopy, macrosCopy, &err, sendKeyMap);
                session->close();  // usbhid'i geri bağlar
            }
        }
        if (!usedSession) {
            if (rawTransport->isOpen() || rawTransport->openFirstSupported()) {
                ok = Protocol::applyProfile(*rawTransport, profileCopy, macrosCopy, &err, sendKeyMap);
            } else {
                err = rawTransport->lastError();
            }
        }
        QMetaObject::invokeMethod(
            this,
            [this, ok, err, sendKeyMap, profileCopy]() {
                activeWorker_ = nullptr;
                if (ok) {
                    if (sendKeyMap) {
                        keyMapDirty_ = false;
                    }
                    // Fareye yazılanı, cihazdan geri okunacağı biçimde "bilinen durum" yap; yoksa sonraki
                    // yoklama uygulamanın kendi değişikliğini dışarıdan gelmiş sanıp modeli yeniden yükler.
                    DeviceStatus expected = lastDeviceStatus_.value_or(DeviceStatus{});
                    expected.dpiValues = Protocol::deviceDpiTable(profileCopy.dpiValues);
                    expected.activeDpiStage = profileCopy.activeDpiStage;
                    expected.pollingRate = profileCopy.pollingRate;
                    expected.fireSpeedMs = std::min<uint16_t>(profileCopy.fireSpeedMs / 10, 30) * 10;
                    expected.ledMode = profileCopy.ledMode;
                    lastDeviceStatus_ = expected;
                    if (pollTimer_ && pollTimer_->isActive()) {
                        pollTimer_->start();
                    }
                }
                setControlsBusy(false);
                const QString msg = ok ? TR(u"Ayarlar yerel olarak kaydedildi ve fareye uygulandı.")
                                       : TR(u"Yerel kaydedildi, donanıma yazılamadı: %1").arg(err);
                statusBar()->showMessage(msg, 5000);
                emit applyFinished(ok, msg);
                if (pendingQuickApply_) {
                    pendingQuickApply_ = false;
                    QTimer::singleShot(0, this, [this]() { applyProfileNow(false); });
                }
            },
            Qt::QueuedConnection);
    });
    activeWorker_ = worker;
    connect(worker, &QThread::finished, worker, &QObject::deleteLater);
    worker->start();
}

void MainWindow::syncFromDevice() {
    syncFromDeviceInternal(false);
}

void MainWindow::pollDeviceStatusOnce() {
    if (workerBusy_ || activeWorker_ != nullptr || !isVisible() || (macroTab_ && macroTab_->isRecording())) {
        return;
    }
    if (!deviceDetected_ || !deviceAccessible_) {
        return;
    }
    syncFromDeviceInternal(true);
}

void MainWindow::syncFromDeviceInternal(bool silent) {
    if (workerBusy_ || activeWorker_ != nullptr) return;
    if (!silent) {
        refreshDeviceStatus();
        if (!deviceDetected_ || !deviceAccessible_) {
            const QString msg = deviceDetected_
                                    ? TR(u"Cihazdan okunamadı: /dev/hidraw erişim izni yok.")
                                    : TR(u"Cihazdan okunamadı: bağlı MS963WB yok.");
            statusBar()->showMessage(msg, 5000);
            emit syncFinished(false, msg);
            return;
        }
        setControlsBusy(true);
        statusBar()->showMessage(TR(u"Cihazdan mevcut ayarlar okunuyor..."));
    } else if (!deviceDetected_ || !deviceAccessible_) {
        return;
    }
    HidTransport* rawTransport = transport_.get();

    QThread* worker = QThread::create([this, rawTransport, silent]() {
        DeviceStatus st;
        QString err;
        bool ok = false;
        if (rawTransport->isOpen() || rawTransport->openFirstSupported()) {
            ok = Protocol::readDeviceStatus(*rawTransport, st, &err);
        } else {
            err = rawTransport->lastError();
        }
        QMetaObject::invokeMethod(
            this,
            [this, ok, st, err, silent]() {
                activeWorker_ = nullptr;
                if (!silent) {
                    setControlsBusy(false);
                }
                if (ok) {
                    // Ham 0 kodu (çok düşük DPI) içeren tablo bozuk sayılır (cihazda [0,1,2,3,4,5] gözlendi).
                    const bool dpiTableValid = std::all_of(
                        st.dpiValues.begin(), st.dpiValues.end(),
                        [](uint16_t v) { return v >= 300; });
                    DeviceStatus effectiveSt = st;
                    // 0x82 yanıtındaki bayt LOD değil aktif kademedir; LOD karşılaştırmaya katılmaz.
                    effectiveSt.lod = lastDeviceStatus_.has_value() ? lastDeviceStatus_->lod
                                                                    : model_.activeProfile().lod;
                    if (!dpiTableValid) {
                        effectiveSt.dpiValues = lastDeviceStatus_.has_value()
                                                    ? lastDeviceStatus_->dpiValues
                                                    : Protocol::deviceDpiTable(model_.activeProfile().dpiValues);
                    }
                    const bool changed = !lastDeviceStatus_.has_value() || (*lastDeviceStatus_ != effectiveSt);
                    lastDeviceStatus_ = effectiveSt;
                    const bool userPending = pendingQuickApply_;
                    if (!dpiTableValid && deviceAccessible_) {
                        // Farenin DPI tablosu sıfırlanmış: bilinen tabloyu bir kez yeniden yaz (en çok 30 sn'de bir).
                        const qint64 now = QDateTime::currentMSecsSinceEpoch();
                        if (now - lastDpiRepairMs_ > 30000) {
                            lastDpiRepairMs_ = now;
                            pendingQuickApply_ = true;
                            statusBar()->showMessage(
                                TR(u"Faredeki DPI tablosu sıfırlanmış görünüyor; kayıtlı DPI değerleri yeniden yazılıyor."),
                                5000);
                        }
                    }
                    // Kullanıcının henüz yazılmamış bir tıklaması bekliyorsa modeli cihazdaki eski değerle ezme.
                    if ((!silent || changed) && !userPending) {
                        auto& p = model_.activeProfile();
                        if (dpiTableValid) {
                            p.dpiValues = st.dpiValues;
                        }
                        p.activeDpiStage = st.activeDpiStage;
                        p.pollingRate = st.pollingRate;
                        p.fireSpeedMs = st.fireSpeedMs;
                        p.ledMode = st.ledMode;
                        performanceTab_->reloadFromModel();
                        ledTab_->reloadFromModel();
                        servicesTab_->reloadFromModel();
                        const QString msg = TR(u"Cihazdan okundu (FW v%1).").arg(st.firmwareVersion);
                        statusBar()->showMessage(msg, 5000);
                        emit syncFinished(true, msg);
                    }
                } else if (!silent) {
                    const QString msg = TR(u"Cihazdan okuma hatası: %1").arg(err);
                    statusBar()->showMessage(msg, 5000);
                    emit syncFinished(false, msg);
                }
                if (pendingQuickApply_) {
                    pendingQuickApply_ = false;
                    QTimer::singleShot(0, this, [this]() { applyProfileNow(false); });
                }
            },
            Qt::QueuedConnection);
    });
    activeWorker_ = worker;
    connect(worker, &QThread::finished, worker, &QObject::deleteLater);
    worker->start();
}

bool MainWindow::importProfileFromFile(const QString& filePath, QString* errorOut) {
    MouseProfile loaded;
    QString errTxt;
    if (ConfigStorage::loadTextProfile(filePath, loaded, &errTxt)) {
        loaded.name = model_.activeProfile().name;
        model_.activeProfile() = std::move(loaded);
        buttonsTab_->reloadFromModel();
        performanceTab_->reloadFromModel();
        ledTab_->reloadFromModel();
        servicesTab_->reloadFromModel();
        return true;
    }
    if (errorOut) {
        *errorOut = TR(u"Profil dosyası okunamadı (%1)").arg(errTxt);
    }
    return false;
}

bool MainWindow::exportProfileToFile(const QString& filePath, QString* errorOut) {
    return ConfigStorage::saveTextProfile(filePath, model_.activeProfile(), errorOut);
}

void MainWindow::onProfileChanged(int index) {
    if (index < 0 || static_cast<size_t>(index) >= kProfileCount) return;
    model_.setActiveProfileIndex(static_cast<size_t>(index));
    buttonsTab_->reloadFromModel();
    performanceTab_->reloadFromModel();
    ledTab_->reloadFromModel();
    servicesTab_->reloadFromModel();
}

void MainWindow::onResetProfileClicked() {
    model_.resetProfile(model_.activeProfileIndex());
    buttonsTab_->reloadFromModel();
    performanceTab_->reloadFromModel();
    ledTab_->reloadFromModel();
    servicesTab_->reloadFromModel();
    statusBar()->showMessage(TR(u"Aktif profil fabrika varsayılanlarına sıfırlandı."), 4000);
}

void MainWindow::onImportProfileClicked() {
    const QString path = QFileDialog::getOpenFileName(
        this, TR(u"Profil İçe Aktar"), QString(),
        TR(u"Profil Dosyaları (*.ini);;Tüm Dosyalar (*)"));
    if (path.isEmpty()) return;
    QString err;
    if (importProfileFromFile(path, &err)) {
        statusBar()->showMessage(TR(u"Profil içe aktarıldı: %1").arg(path), 4000);
    } else {
        QMessageBox::warning(this, TR(u"İçe Aktarma Hatası"), err);
    }
}

void MainWindow::onExportProfileClicked() {
    const QString path = QFileDialog::getSaveFileName(
        this, TR(u"Profil Dışa Aktar"), QStringLiteral("profile.ini"),
        TR(u"Profil Dosyası (*.ini)"));
    if (path.isEmpty()) return;
    QString err;
    if (exportProfileToFile(path, &err)) {
        statusBar()->showMessage(TR(u"Profil dışa aktarıldı: %1").arg(path), 4000);
    } else {
        QMessageBox::warning(this, TR(u"Dışa Aktarma Hatası"), err);
    }
}

QString MainWindow::aboutText() {
    const QString ver = QCoreApplication::applicationVersion().isEmpty()
                            ? QStringLiteral(MS963WB_VERSION)
                            : QCoreApplication::applicationVersion();
    return QStringLiteral("<h3>%1 %2</h3>"
                          "<ol>"
                          "<li>%3</li>"
                          "<li>%4</li>"
                          "<li>%5</li>"
                          "</ol>")
        .arg(TR(u"Havit MS963WB Kontrol Merkezi"),
             ver,
             TR(u"Resmi olmayan topluluk yazılımıdır; Havit veya Telink ile bağlantısı, onayı ya da sponsorluğu yoktur. Marka adları yalnızca uyumlu donanımı belirtmek için kullanılır."),
             TR(u"Yazılım AGPL-3.0-only lisansı altında \"olduğu gibi\" (AS-IS), hiçbir açık veya zımni garanti verilmeksizin sunulur; kullanımdan doğabilecek sorumluluk kullanıcıya aittir."),
             TR(u"Firmware yazmaz veya güncellemez; yalnızca standart USB HID yapılandırma komutlarını kullanır."));
}

void MainWindow::onAboutClicked() {
    QMessageBox::about(this, TR(u"Hakkında"), aboutText());
}

void MainWindow::onCopyUdevCommandClicked() {
    if (auto* cb = QApplication::clipboard()) {
        cb->setText(QString::fromLatin1(kUdevInstallCmd));
    }
    statusBar()->showMessage(TR(u"udev kurulum komutu panoya kopyalandı."), 4000);
}

void MainWindow::promptSelfInstall() {
    const QString ver = QCoreApplication::applicationVersion();
    const auto st = SelfInstall::state(ver);
    if (st != SelfInstall::State::NotInstalled && st != SelfInstall::State::InstalledOlder) return;

    QSettings state(QDir(configDir_).filePath(QStringLiteral("state.ini")), QSettings::IniFormat);
    const bool update = (st == SelfInstall::State::InstalledOlder);
    if (!update && state.value(QStringLiteral("InstallPromptDisabled"), false).toBool()) return;
    if (update && state.value(QStringLiteral("SkippedUpdateVersion")).toString() == ver) return;

    QMessageBox box(this);
    box.setIcon(QMessageBox::Question);
    box.setWindowTitle(update ? TR(u"Güncelle") : TR(u"Sisteme ekle"));
    box.setText(update
        ? TR(u"Kurulu sürüm %1, bu sürüm %2. Kurulu sürüm güncellensin mi?").arg(SelfInstall::installedVersion(), ver)
        : TR(u"Uygulama uygulama menüsüne eklensin mi? Eklenince bu AppImage dosyasına artık ihtiyaç kalmaz."));
    auto* yes = box.addButton(update ? TR(u"Güncelle") : TR(u"Ekle"), QMessageBox::AcceptRole);
    box.addButton(TR(u"Şimdi değil"), QMessageBox::RejectRole);
    auto* never = box.addButton(update ? TR(u"Bu sürümü atla") : TR(u"Bir daha sorma"), QMessageBox::DestructiveRole);
    box.exec();
    if (box.clickedButton() == never) {
        if (update) state.setValue(QStringLiteral("SkippedUpdateVersion"), ver);
        else state.setValue(QStringLiteral("InstallPromptDisabled"), true);
        state.sync();
    } else if (box.clickedButton() == yes) {
        onInstallClicked();
    }
}

void MainWindow::onInstallClicked() {
    QString err;
    const bool update = SelfInstall::state(QCoreApplication::applicationVersion()) == SelfInstall::State::InstalledOlder;
    if (SelfInstall::install(QCoreApplication::applicationVersion(), &err)) {
        QMessageBox::information(this, TR(u"Tamam"),
            update ? TR(u"Güncellendi. Yeni sürüm bir sonraki açılışta kullanılır.")
                   : TR(u"Eklendi. Artık uygulama menüsünden açabilirsin; indirdiğin AppImage dosyasını silebilirsin."));
    } else {
        QMessageBox::warning(this, TR(u"Hata"), err);
    }
}

void MainWindow::onUninstallClicked() {
    if (QMessageBox::question(this, TR(u"Sistemden kaldır"),
            TR(u"Uygulama kopyası, menü kısayolu ve basılı tutma servisi silinsin mi?")) != QMessageBox::Yes) return;
    const bool wipe = QMessageBox::question(this, TR(u"Ayarlar"),
            TR(u"Profillerin ve ayarların da silinsin mi? (Hayır: ayarların korunur)")) == QMessageBox::Yes;
    QString err;
    if (SelfInstall::uninstall(configDir_, wipe, &err)) {
        QMessageBox::information(this, TR(u"Tamam"), TR(u"Kaldırıldı."));
    } else {
        QMessageBox::warning(this, TR(u"Hata"), err);
    }
}

}  // namespace ms963wb
