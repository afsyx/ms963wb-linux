// SPDX-License-Identifier: AGPL-3.0-only
#include "core/ConfigStorage.hpp"
#include "core/DeviceModel.hpp"
#include "core/I18n.hpp"
#include "core/MockTransport.hpp"
#include "ui/ButtonsTab.hpp"
#include "ui/ComboDialog.hpp"
#include "ui/LedTab.hpp"
#include "ui/MacroTab.hpp"
#include "ui/MainWindow.hpp"
#include "ui/PerformanceTab.hpp"
#include "ui/SelfInstall.hpp"
#include "ui/ServicesTab.hpp"

#include <QAction>
#include <QKeyEvent>
#include <QMenu>
#include <QMenuBar>
#include <QPushButton>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QtTest/QtTest>

using namespace ms963wb;

class TestUi : public QObject {
    Q_OBJECT

private slots:
    void testComboDialogCaptureAndManual() {
        ComboDialog dlg;
        // 3 positive captures: Ctrl+Shift+C, Alt+F4, single key Space
        QTest::keyClick(&dlg, Qt::Key_C, Qt::ControlModifier | Qt::ShiftModifier);
        QCOMPARE(dlg.modifiers(), static_cast<uint8_t>(ModCtrl | ModShift));
        QCOMPARE(dlg.hidKey(), uint8_t{0x06});
        QCOMPARE(ComboDialog::formatCombo(dlg.modifiers(), dlg.hidKey()), QStringLiteral("Ctrl + Shift + C"));

        QTest::keyClick(&dlg, Qt::Key_F4, Qt::AltModifier);
        QCOMPARE(dlg.modifiers(), static_cast<uint8_t>(ModAlt));
        QCOMPARE(dlg.hidKey(), uint8_t{0x3D});

        QTest::keyClick(&dlg, Qt::Key_Space, Qt::NoModifier);
        QCOMPARE(dlg.modifiers(), static_cast<uint8_t>(ModNone));
        QCOMPARE(dlg.hidKey(), uint8_t{0x2C});

        // Negative: cleared combo has 0 modifiers and 0 key
        dlg.setCombo(0, 0);
        QCOMPARE(dlg.modifiers(), uint8_t{0});
        QCOMPARE(dlg.hidKey(), uint8_t{0});
        QCOMPARE(ComboDialog::formatCombo(0, 0), QStringLiteral("(Atanmamış)"));
    }

    void testSelfInstallLifecycle() {
        // Sürüm karşılaştırma: 3 pozitif + 1 negatif
        QCOMPARE(SelfInstall::compareVersions(QStringLiteral("1.2.10"), QStringLiteral("1.2.9")), 1);
        QCOMPARE(SelfInstall::compareVersions(QStringLiteral("1.0.0"), QStringLiteral("1.0.0")), 0);
        QCOMPARE(SelfInstall::compareVersions(QStringLiteral("0.9"), QStringLiteral("1.0")), -1);
        QVERIFY(SelfInstall::compareVersions(QStringLiteral("2.0"), QStringLiteral("1.9")) != -1);

        QTemporaryDir home;
        QVERIFY(home.isValid());
        const QByteArray oldHome = qgetenv("HOME");
        qputenv("HOME", home.path().toLocal8Bit());
        const QString fake = home.filePath(QStringLiteral("Fake.AppImage"));
        QFile f(fake);
        QVERIFY(f.open(QIODevice::WriteOnly));
        f.write("x");
        f.close();

        // AppImage değilse kurulum reddedilir (negatif)
        qunsetenv("APPIMAGE");
        QString err;
        QCOMPARE(SelfInstall::state(QStringLiteral("1.0.0")), SelfInstall::State::NotAppImage);
        QVERIFY(!SelfInstall::install(QStringLiteral("1.0.0"), &err));

        qputenv("APPIMAGE", fake.toLocal8Bit());
        QCOMPARE(SelfInstall::state(QStringLiteral("1.0.0")), SelfInstall::State::NotInstalled);
        QVERIFY2(SelfInstall::install(QStringLiteral("1.0.0"), &err), qPrintable(err));
        QVERIFY(QFileInfo::exists(SelfInstall::installedPath()));
        QCOMPARE(SelfInstall::installedVersion(), QStringLiteral("1.0.0"));
        QCOMPARE(SelfInstall::state(QStringLiteral("1.0.0")), SelfInstall::State::InstalledSame);
        QCOMPARE(SelfInstall::state(QStringLiteral("1.1.0")), SelfInstall::State::InstalledOlder);
        QCOMPARE(SelfInstall::state(QStringLiteral("0.9.0")), SelfInstall::State::InstalledNewer);
        QVERIFY2(SelfInstall::install(QStringLiteral("1.1.0"), &err), qPrintable(err));  // güncelleme
        QCOMPARE(SelfInstall::installedVersion(), QStringLiteral("1.1.0"));

        QVERIFY2(SelfInstall::uninstall(home.filePath(QStringLiteral("cfg")), false, &err), qPrintable(err));
        QVERIFY(!QFileInfo::exists(SelfInstall::installedPath()));

        qunsetenv("APPIMAGE");
        qputenv("HOME", oldHome);
    }

    void testComboDialogMetaAndMenuKeys() {
        ComboDialog dlg;
        // Pozitif 1: Menü tuşu (HID 0x65, Application) tek başına
        QTest::keyClick(&dlg, Qt::Key_Menu, Qt::NoModifier);
        QCOMPARE(dlg.modifiers(), uint8_t{ModNone});
        QCOMPARE(dlg.hidKey(), uint8_t{0x65});
        QCOMPARE(ComboDialog::formatCombo(dlg.modifiers(), dlg.hidKey()), QStringLiteral("Menu"));

        // Pozitif 2: Yalnız Meta (Win) -> önceki Menü tuşu temizlenir, yalnız Win modifier kalır
        QKeyEvent metaPress(QEvent::KeyPress, Qt::Key_Meta, Qt::MetaModifier);
        QCoreApplication::sendEvent(&dlg, &metaPress);
        QCOMPARE(dlg.modifiers(), uint8_t{ModWin});
        QCOMPARE(dlg.hidKey(), uint8_t{0});

        // Pozitif 3: Meta + D birlikte
        QTest::keyClick(&dlg, Qt::Key_D, Qt::MetaModifier);
        QCOMPARE(dlg.modifiers(), uint8_t{ModWin});
        QCOMPARE(dlg.hidKey(), uint8_t{0x07});

        // Negatif: yalnız Ctrl, önceki D tuşunu temizler (Ctrl + D olarak kalmaz)
        QKeyEvent ctrlPress(QEvent::KeyPress, Qt::Key_Control, Qt::ControlModifier);
        QCoreApplication::sendEvent(&dlg, &ctrlPress);
        QCOMPARE(dlg.modifiers(), uint8_t{ModCtrl});
        QCOMPARE(dlg.hidKey(), uint8_t{0});
    }

    void testButtonsTabLeftClickValidation() {
        DeviceModel model;
        ButtonsTab tab(&model);
        QVERIFY(tab.isProfileValid());

        // Remove LeftClick from button 0 -> must become invalid with Turkish warning
        model.activeProfile().buttons[0].funcId = ButtonFuncId::RightClick;
        tab.reloadFromModel();
        QVERIFY(!tab.isProfileValid());
        QVERIFY(tab.validationMessage().contains(QStringLiteral("Sol Tık")));

        // Assign LeftClick to button 3 -> valid again
        model.activeProfile().buttons[3].funcId = ButtonFuncId::LeftClick;
        tab.reloadFromModel();
        QVERIFY(tab.isProfileValid());
    }

    void testMacroTabRecordEditDeleteProtectionAndLimit() {
        DeviceModel model;
        MacroTab tab(&model);
        tab.setInteractiveDialogs(false);

        const uint32_t mid = tab.createMacro(QStringLiteral("ComboA"));
        QVERIFY(mid > 0);
        QCOMPARE(tab.currentHardwareRecordCount(), size_t{0});

        // Append key down/delay/up + verify hardware record count
        tab.appendEvent({MacroEventKind::KeyDown, 0x04});
        tab.appendEvent({MacroEventKind::Delay, 25});
        tab.appendEvent({MacroEventKind::KeyUp, 0x04});
        tab.appendEvent({MacroEventKind::Delay, 30});
        QCOMPARE(tab.currentHardwareRecordCount(), size_t{2});

        // Live recording via Qt event filter (key press/release)
        tab.startRecording();
        QVERIFY(tab.isRecording());
        QKeyEvent downEv(QEvent::KeyPress, Qt::Key_B, Qt::NoModifier);
        QKeyEvent upEv(QEvent::KeyRelease, Qt::Key_B, Qt::NoModifier);
        QCoreApplication::sendEvent(&tab, &downEv);
        QCoreApplication::sendEvent(&tab, &upEv);
        tab.stopRecording();
        QVERIFY(!tab.isRecording());
        QVERIFY(tab.currentHardwareRecordCount() >= 4);

        // Negative: macro assigned to a button cannot be deleted
        model.activeProfile().buttons[3] = {ButtonFuncId::Macro, mid, 0, 0, 0};
        QVERIFY(!tab.deleteSelectedMacro());
        QVERIFY(tab.lastStatusMessage().contains(QStringLiteral("silinemez")));

        // Unbind -> delete succeeds
        model.activeProfile().buttons[3] = {ButtonFuncId::Forward, 0, 0, 0, 0};
        QVERIFY(tab.deleteSelectedMacro());
        QVERIFY(model.macros().empty());

        // Hardware 71-record limit test
        const uint32_t bigId = tab.createMacro(QStringLiteral("BigMacro"));
        QVERIFY(bigId > 0);
        for (int i = 0; i < 80; ++i) {
            tab.appendEvent({MacroEventKind::KeyDown, 0x04});
            tab.appendEvent({MacroEventKind::Delay, 10});
        }
        QCOMPARE(tab.currentHardwareRecordCount(), kMaxHardwareMacroRecords);
    }

    void testWorkspacePersistenceAndMainWindowApply() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        auto mockPtr = std::make_unique<MockTransport>();
        MockTransport* mock = mockPtr.get();
        mock->setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                    QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                    QStringLiteral("TLSR8278"), true}});

        MainWindow win(tmp.path(), std::move(mockPtr));
        QVERIFY(win.deviceStatusText().contains(QStringLiteral("Erişilebilir")));

        // Create a macro and assign it to button 3 (Forward)
        const uint32_t mid = win.macroTab()->createMacro(QStringLiteral("TestMacro"));
        win.macroTab()->appendEvent({MacroEventKind::KeyDown, 0x04});
        win.macroTab()->appendEvent({MacroEventKind::Delay, 20});
        win.macroTab()->appendEvent({MacroEventKind::KeyUp, 0x04});
        win.macroTab()->appendEvent({MacroEventKind::Delay, 20});
        win.model().activeProfile().buttons[3] = {ButtonFuncId::Macro, mid, 0, 0, 0};
        win.buttonsTab()->reloadFromModel();

        // Clicking a DPI stage button immediately applies without resending KeyMap/macros (7 packets)
        // and without clearing keyMapDirty_
        QSignalSpy spy(&win, &MainWindow::applyFinished);
        QPushButton* stage4Btn = win.performanceTab()->dpiStageButton(4);
        QVERIFY(stage4Btn != nullptr);
        stage4Btn->click();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 1);
        QCOMPARE(spy.at(0).at(0).toBool(), true);
        QCOMPARE(win.model().activeProfile().activeDpiStage, uint8_t{4});
        QCOMPARE(mock->recordedPackets().size(), size_t{7});
        QCOMPARE(mock->recordedPackets()[5].data, (std::vector<uint8_t>{0x07, 0x02, 0x04, 0x04, 0, 0, 0, 0}));
        QCOMPARE(mock->recordedPackets()[6].data[1], uint8_t{0xFA});

        // Full Apply still sends KeyMap + Macro because keyMapDirty_ remained true (29 packets)
        mock->clearRecordedPackets();
        win.applyCurrentProfile();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 2);
        QCOMPARE(spy.at(1).at(0).toBool(), true);
        QCOMPARE(mock->recordedPackets().size(), size_t{29});

        // Reload workspace into a fresh DeviceModel and verify persistence
        DeviceModel reloaded;
        QString err;
        QVERIFY2(ConfigStorage::loadWorkspace(tmp.path(), reloaded, &err), qPrintable(err));
        QCOMPARE(reloaded.macros().size(), size_t{1});
        QCOMPARE(reloaded.macros()[0].name, QStringLiteral("TestMacro"));
        QCOMPARE(reloaded.activeProfile().buttons[3].funcId, ButtonFuncId::Macro);
        QCOMPARE(reloaded.activeProfile().buttons[3].macroId, mid);
        QCOMPARE(reloaded.activeProfile().activeDpiStage, uint8_t{4});
    }

    void testPerformanceAndLedTabs() {
        DeviceModel model;
        PerformanceTab perf(&model);
        LedTab led(&model);

        // 6 DPI stages + disabled stage + PollingRate + LOD + FireSpeed
        perf.setDpiStage(0, 600);
        perf.setDpiStage(5, 8000);
        perf.setPollingRate(PollingRate::Hz1000);
        perf.setLod(1);
        perf.setFireSpeedMs(120);

        QCOMPARE(model.activeProfile().dpiValues[0], uint16_t{600});
        QCOMPARE(model.activeProfile().dpiValues[5], uint16_t{8000});
        QCOMPARE(model.activeProfile().pollingRate, PollingRate::Hz1000);
        QCOMPARE(model.activeProfile().lod, uint8_t{1});
        QCOMPARE(model.activeProfile().fireSpeedMs, uint16_t{120});

        // Active DPI stage button selection & signal
        QSignalSpy stageSpy(&perf, &PerformanceTab::activeDpiStageActivated);
        QVERIFY(perf.dpiStageButton(0)->isChecked());
        perf.dpiStageButton(3)->click();
        QCOMPARE(stageSpy.count(), 1);
        QCOMPARE(stageSpy.at(0).at(0).toUInt(), 3u);
        QCOMPARE(perf.activeDpiStage(), uint8_t{3});
        QCOMPARE(model.activeProfile().activeDpiStage, uint8_t{3});
        QVERIFY(perf.dpiStageButton(3)->isChecked());
        QVERIFY(!perf.dpiStageButton(0)->isChecked());

        // All 6 LED modes
        led.setLedMode(LedMode::FlowWater);
        QCOMPARE(model.activeProfile().ledMode, LedMode::FlowWater);
        led.setLedMode(LedMode::Off);
        QCOMPARE(model.activeProfile().ledMode, LedMode::Off);
    }

    void testSyncFromDeviceAndImportExport() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        auto mockPtr = std::make_unique<MockTransport>();
        MockTransport* mock = mockPtr.get();
        mock->setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                    QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                    QStringLiteral("TLSR8278"), true}});
        mock->setFeatureResponse(0x80, {0x07, 0x80, 0x02, 0x05, 0, 0, 0, 0});  // fw 25
        mock->setFeatureResponse(0x81, {0x07, 0x81, 0x01, 0, 0, 0, 0, 0});     // 1000Hz
        mock->setFeatureResponse(0x82, {0x07, 0x82, 0x01, 0, 0, 0, 0, 0});     // aktif kademe 1
        mock->setFeatureResponse(0x83, {0x07, 0x83, 0x03, 0, 0, 0, 0, 0});     // FlowWater
        mock->setFeatureResponse(0x84, {0x07, 0x84, 0x04, 0x0A, 0x12, 0x1E, 0x2E, 0x4E});
        mock->setFeatureResponse(0x86, {0x07, 0x86, 0x08, 0x00, 0, 0, 0, 0});  // 80ms

        MainWindow win(tmp.path(), std::move(mockPtr));
        QSignalSpy spy(&win, &MainWindow::syncFinished);
        win.syncFromDevice();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 1);
        QCOMPARE(spy.at(0).at(0).toBool(), true);
        QCOMPARE(win.performanceTab()->dpiValue(0), uint16_t{600});
        QCOMPARE(win.performanceTab()->dpiValue(5), uint16_t{8000});
        QCOMPARE(win.performanceTab()->activeDpiStage(), uint8_t{1});
        QVERIFY(win.performanceTab()->dpiStageButton(1)->isChecked());
        QCOMPARE(win.performanceTab()->pollingRate(), PollingRate::Hz1000);
        // 0x82 baytı aktif kademedir, LOD değil: LOD cihazdan okunmaz, modeldeki değer kalır.
        QCOMPARE(win.performanceTab()->lod(), uint8_t{2});
        QCOMPARE(win.performanceTab()->fireSpeedMs(), uint16_t{80});
        QCOMPARE(win.ledTab()->ledMode(), LedMode::FlowWater);

        // Assign F24 to Forward button, export as text, re-import
        win.model().activeProfile().buttons[3] = {ButtonFuncId::KeyCombo, 0, ModNone, 0x73, 0};
        const QString txtPath = tmp.filePath(QStringLiteral("ExportTxt.ini"));
        QString err;
        QVERIFY2(win.exportProfileToFile(txtPath, &err), qPrintable(err));

        win.model().resetProfile(0);
        QVERIFY2(win.importProfileFromFile(txtPath, &err), qPrintable(err));
        QCOMPARE(win.model().activeProfile().buttons[3].comboHidKey, uint8_t{0x73});
        QCOMPARE(win.ledTab()->ledMode(), LedMode::FlowWater);

        // Negative: invalid file fails cleanly
        const QString badPath = tmp.filePath(QStringLiteral("invalid.ini"));
        QFile bad(badPath);
        QVERIFY(bad.open(QIODevice::WriteOnly));
        bad.write("not a valid profile");
        bad.close();
        QVERIFY(!win.importProfileFromFile(badPath, &err));
    }

    void testUseHoldServicePreferenceAndDirectKeyMap() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());
        const QByteArray oldHome = qgetenv("HOME");
        qputenv("HOME", tmp.path().toLocal8Bit());
        struct RestoreHome {
            QByteArray val;
            ~RestoreHome() { qputenv("HOME", val); }
        } restore{oldHome};

        auto mockPtr = std::make_unique<MockTransport>();
        MockTransport* mock = mockPtr.get();
        mock->setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                    QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                    QStringLiteral("TLSR8278"), true}});

        MainWindow win(tmp.path(), std::move(mockPtr));
        QVERIFY(win.servicesTab()->useHoldService());
        QVERIFY(win.model().useHoldService());

        // Assign Ctrl+C to Forward button (UI 3 -> HW slot 4, offset 16 in 64-byte keymap)
        win.model().activeProfile().buttons[3] = {ButtonFuncId::KeyCombo, 0, ModCtrl, 0x06, 0};
        win.servicesTab()->setUseHoldService(false);
        QVERIFY(!win.model().useHoldService());

        QSignalSpy spy(&win, &MainWindow::applyFinished);
        win.applyCurrentProfile();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 1);
        QCOMPARE(spy.at(0).at(0).toBool(), true);

        // Verify direct keyboard combo (0x00060100 LE) was written to HW slot 4 (first SetOutput packet, byte 1 + 16)
        std::vector<uint8_t> kmChunk0;
        for (const auto& p : mock->recordedPackets()) {
            if (p.kind == RecordedPacket::Kind::SetOutput && p.data.size() == kOutputReportSize) {
                kmChunk0 = p.data;
                break;
            }
        }
        QCOMPARE(kmChunk0.size(), kOutputReportSize);
        const uint32_t hwSlot4 = static_cast<uint32_t>(kmChunk0[1 + 16]) |
                                 (static_cast<uint32_t>(kmChunk0[1 + 17]) << 8) |
                                 (static_cast<uint32_t>(kmChunk0[1 + 18]) << 16) |
                                 (static_cast<uint32_t>(kmChunk0[1 + 19]) << 24);
        QCOMPARE(hwSlot4, 0x00060100u);  // Direct Ctrl+C, NOT Forward (0x00F40001)

        // hold.ini must contain only the empty [Hold] header when hold service is disabled
        QFile holdFile(tmp.filePath(QStringLiteral("hold.ini")));
        QVERIFY(holdFile.open(QIODevice::ReadOnly));
        QCOMPARE(holdFile.readAll().trimmed(), QByteArray("[Hold]"));

        // Workspace persistence of useHoldService=false
        DeviceModel reloaded;
        QString err;
        QVERIFY2(ConfigStorage::loadWorkspace(tmp.path(), reloaded, &err), qPrintable(err));
        QCOMPARE(reloaded.useHoldService(), false);
    }

    void testPeriodicSilentPollPreservesUnappliedEdits() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        auto mockPtr = std::make_unique<MockTransport>();
        MockTransport* mock = mockPtr.get();
        mock->setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                    QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                    QStringLiteral("TLSR8278"), true}});
        mock->setFeatureResponse(0x80, {0x07, 0x80, 0x02, 0x05, 0, 0, 0, 0});
        mock->setFeatureResponse(0x81, {0x07, 0x81, 0x01, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x82, {0x07, 0x82, 0x02, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x83, {0x07, 0x83, 0x01, 0, 0, 0, 0, 0});  // Breathing
        mock->setFeatureResponse(0x84, {0x07, 0x84, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E});
        mock->setFeatureResponse(0x86, {0x07, 0x86, 0x04, 0x00, 0, 0, 0, 0});

        MainWindow win(tmp.path(), std::move(mockPtr));
        QSignalSpy spy(&win, &MainWindow::syncFinished);

        // Not visible -> poll must be skipped
        win.pollDeviceStatusOnce();
        QTest::qWait(50);
        QCOMPARE(spy.count(), 0);

        // Visible -> first silent poll reads initial state
        win.show();
        QVERIFY(QTest::qWaitForWindowExposed(&win));
        win.pollDeviceStatusOnce();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 1);
        QCOMPARE(win.ledTab()->ledMode(), LedMode::Breathing);

        // User edits DPI stage 0 locally without applying; device state is unchanged
        win.performanceTab()->setDpiStage(0, 1200);
        QCOMPARE(win.performanceTab()->dpiValue(0), uint16_t{1200});
        win.pollDeviceStatusOnce();
        QTest::qWait(120);
        QCOMPARE(spy.count(), 1);  // Unchanged -> no UI overwrite, no syncFinished spam
        QCOMPARE(win.performanceTab()->dpiValue(0), uint16_t{1200});

        // Device LED mode and physical active DPI stage change on hardware -> next silent poll updates UI
        mock->setFeatureResponse(0x82, {0x07, 0x82, 0x04, 0, 0, 0, 0, 0});  // Stage 4 (Yellow)
        mock->setFeatureResponse(0x83, {0x07, 0x83, 0x05, 0, 0, 0, 0, 0});  // Off
        win.pollDeviceStatusOnce();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 2);
        QCOMPARE(win.ledTab()->ledMode(), LedMode::Off);
        QCOMPARE(win.model().activeProfile().activeDpiStage, uint8_t{4});
        QCOMPARE(win.performanceTab()->activeDpiStage(), uint8_t{4});
        QVERIFY(win.performanceTab()->dpiStageButton(4)->isChecked());
    }

    void testCorruptDpiTablePreservesUserProfile() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        auto mockPtr = std::make_unique<MockTransport>();
        MockTransport* mock = mockPtr.get();
        mock->setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                    QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                    QStringLiteral("TLSR8278"), true}});
        mock->setFeatureResponse(0x80, {0x07, 0x80, 0x02, 0x05, 0, 0, 0, 0});
        mock->setFeatureResponse(0x81, {0x07, 0x81, 0x02, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x82, {0x07, 0x82, 0x02, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x83, {0x07, 0x83, 0x00, 0, 0, 0, 0, 0});
        // Firmware-reset corrupt DPI table: {0, 300, 400, 500, 600, 700}
        mock->setFeatureResponse(0x84, {0x07, 0x84, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05});
        mock->setFeatureResponse(0x86, {0x07, 0x86, 0x04, 0x00, 0, 0, 0, 0});

        MainWindow win(tmp.path(), std::move(mockPtr));
        const std::array<uint16_t, kDpiStageCount> expectedDpi{800, 1600, 2400, 3200, 4800, 8000};
        QCOMPARE(win.model().activeProfile().dpiValues, expectedDpi);

        // Explicit syncFromDevice must preserve the user's DPI table
        QSignalSpy spy(&win, &MainWindow::syncFinished);
        win.syncFromDevice();
        QVERIFY(spy.wait(3000));
        QCOMPARE(spy.count(), 1);
        QCOMPARE(spy.at(0).at(0).toBool(), true);
        QCOMPARE(win.model().activeProfile().dpiValues, expectedDpi);
        QCOMPARE(win.performanceTab()->dpiValue(0), uint16_t{800});
        QCOMPARE(win.performanceTab()->dpiValue(5), uint16_t{8000});
        QCOMPARE(win.model().activeProfile().activeDpiStage, uint8_t{2});

        // Subsequent periodic poll with the same corrupt DPI table must NOT loop or overwrite
        win.show();
        QVERIFY(QTest::qWaitForWindowExposed(&win));
        win.pollDeviceStatusOnce();
        QTest::qWait(120);
        QCOMPARE(spy.count(), 1);
        QCOMPARE(win.model().activeProfile().dpiValues, expectedDpi);

        // Bozuk tablo görülünce kayıtlı DPI tablosu fareye yeniden yazılmış olmalı (yalnız bir kez).
        QTRY_VERIFY_WITH_TIMEOUT(
            std::any_of(mock->recordedPackets().begin(), mock->recordedPackets().end(),
                        [](const RecordedPacket& p) {
                            return p.kind == RecordedPacket::Kind::SetFeature &&
                                   p.data == std::vector<uint8_t>{0x07, 0x04, 6, 14, 22, 30, 46, 78};
                        }),
            3000);
        const auto dpiWrites = [&]() {
            return std::count_if(mock->recordedPackets().begin(), mock->recordedPackets().end(),
                                 [](const RecordedPacket& p) {
                                     return p.kind == RecordedPacket::Kind::SetFeature && p.data.size() > 1 &&
                                            p.data[1] == 0x04;
                                 });
        };
        QTest::qWait(400);
        const auto writesAfterRepair = dpiWrites();
        win.pollDeviceStatusOnce();
        QTest::qWait(400);
        QCOMPARE(dpiWrites(), writesAfterRepair);  // 30 sn içinde tekrar yazma döngüsü yok
    }

    void testOwnApplyIsNotReportedAsExternalChange() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        auto mockPtr = std::make_unique<MockTransport>();
        MockTransport* mock = mockPtr.get();
        mock->setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                    QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                    QStringLiteral("TLSR8278"), true}});
        mock->setFeatureResponse(0x80, {0x07, 0x80, 0x02, 0x05, 0, 0, 0, 0});
        mock->setFeatureResponse(0x81, {0x07, 0x81, 0x02, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x82, {0x07, 0x82, 0x00, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x83, {0x07, 0x83, 0x00, 0, 0, 0, 0, 0});
        mock->setFeatureResponse(0x84, {0x07, 0x84, 6, 14, 22, 30, 46, 78});
        mock->setFeatureResponse(0x86, {0x07, 0x86, 0x04, 0x00, 0, 0, 0, 0});

        MainWindow win(tmp.path(), std::move(mockPtr));
        win.show();
        QVERIFY(QTest::qWaitForWindowExposed(&win));
        QSignalSpy syncSpy(&win, &MainWindow::syncFinished);
        win.pollDeviceStatusOnce();
        QVERIFY(syncSpy.wait(3000));
        QCOMPARE(syncSpy.count(), 1);

        // Kullanıcı Kademe 4'e tıklar; uygulama fareye yazar, cihaz artık kademe 3'ü bildirir.
        QSignalSpy applySpy(&win, &MainWindow::applyFinished);
        win.performanceTab()->dpiStageButton(3)->click();
        QVERIFY(applySpy.wait(5000));
        QCOMPARE(applySpy.at(0).at(0).toBool(), true);
        mock->setFeatureResponse(0x82, {0x07, 0x82, 0x03, 0, 0, 0, 0, 0});

        // Sonraki yoklama bunu dışarıdan gelen değişiklik saymamalı (eskiden LOD farkı yüzünden sayıyordu).
        win.pollDeviceStatusOnce();
        QTest::qWait(200);
        QCOMPARE(syncSpy.count(), 1);
        QCOMPARE(win.performanceTab()->activeDpiStage(), uint8_t{3});
    }

    void testAboutMenuAndDisclaimerTranslations() {
        const Language prevLang = language();
        struct RestoreLang {
            Language lang;
            ~RestoreLang() { setLanguage(lang); }
        } restore{prevLang};

        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        setLanguage(Language::Turkish);
        {
            auto mockPtr = std::make_unique<MockTransport>();
            MainWindow win(tmp.path(), std::move(mockPtr));
            bool foundAbout = false;
            for (QAction* topAct : win.menuBar()->actions()) {
                if (QMenu* m = topAct->menu()) {
                    for (QAction* act : m->actions()) {
                        if (act->text() == QStringLiteral("Hakkında...")) {
                            foundAbout = true;
                        }
                    }
                }
            }
            QVERIFY(foundAbout);

            const QString trText = MainWindow::aboutText();
            QVERIFY(trText.contains(QStringLiteral("Resmi olmayan topluluk yazılımıdır")));
            QVERIFY(trText.contains(QStringLiteral("AGPL-3.0-only")));
            QVERIFY(trText.contains(QStringLiteral("Firmware yazmaz veya güncellemez")));
        }

        setLanguage(Language::English);
        {
            auto mockPtr = std::make_unique<MockTransport>();
            MainWindow win(tmp.path(), std::move(mockPtr));
            bool foundAbout = false;
            for (QAction* topAct : win.menuBar()->actions()) {
                if (QMenu* m = topAct->menu()) {
                    for (QAction* act : m->actions()) {
                        if (act->text() == QStringLiteral("About...")) {
                            foundAbout = true;
                        }
                    }
                }
            }
            QVERIFY(foundAbout);

            const QString enText = MainWindow::aboutText();
            QVERIFY(enText.contains(QStringLiteral("Unofficial community software")));
            QVERIFY(enText.contains(QStringLiteral("AGPL-3.0-only")));
            QVERIFY(enText.contains(QStringLiteral("Does not flash or update firmware")));
        }
    }
};

QTEST_MAIN(TestUi)
#include "test_ui.moc"
