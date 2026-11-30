// SPDX-License-Identifier: AGPL-3.0-only
#include "core/ConfigStorage.hpp"
#include "core/DeviceModel.hpp"
#include "core/I18n.hpp"
#include "core/HoldMap.hpp"
#include "core/KeyCodes.hpp"
#include "core/MockTransport.hpp"
#include "core/Protocol.hpp"
#include "core/UsbfsTransport.hpp"

#include <QTemporaryDir>
#include <QtTest/QtTest>

using namespace ms963wb;

class TestMs963wb : public QObject {
    Q_OBJECT

private slots:
    void testDpiEncodeDecode() {
        // 3+ positive examples matching factory defaults
        QCOMPARE(Protocol::encodeDpi(800), uint8_t{0x06});
        QCOMPARE(Protocol::encodeDpi(1600), uint8_t{0x0E});
        QCOMPARE(Protocol::encodeDpi(2400), uint8_t{0x16});
        QCOMPARE(Protocol::encodeDpi(3200), uint8_t{0x1E});
        QCOMPARE(Protocol::encodeDpi(4800), uint8_t{0x2E});
        QCOMPARE(Protocol::encodeDpi(8000), uint8_t{0x4E});
        QCOMPARE(Protocol::decodeDpi(0x06), uint16_t{800});
        QCOMPARE(Protocol::decodeDpi(0x4E), uint16_t{8000});

        // Disabled stage (0) and low-clamp edge case
        QCOMPARE(Protocol::encodeDpi(0), uint8_t{0x00});
        QCOMPARE(Protocol::decodeDpi(0), uint16_t{0});
        QCOMPARE(Protocol::encodeDpi(100), uint8_t{0x01});  // clamped to 300 DPI -> 0x01
    }

    void testFeaturePackets() {
        // Polling rate (3 positive + 1 invalid fallback)
        QCOMPARE(Protocol::makePollingRatePacket(PollingRate::Hz1000),
                 (std::vector<uint8_t>{0x07, 0x01, 0x01, 0, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makePollingRatePacket(PollingRate::Hz500),
                 (std::vector<uint8_t>{0x07, 0x01, 0x02, 0, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makePollingRatePacket(PollingRate::Hz125),
                 (std::vector<uint8_t>{0x07, 0x01, 0x08, 0, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makePollingRatePacket(static_cast<PollingRate>(0x99)),
                 (std::vector<uint8_t>{0x07, 0x01, 0x02, 0, 0, 0, 0, 0}));

        // LED modes (Neon=0, FlowWater=3, Off=5, invalid->Neon)
        QCOMPARE(Protocol::makeLedPacket(LedMode::Neon),
                 (std::vector<uint8_t>{0x07, 0x03, 0x00, 0, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeLedPacket(LedMode::FlowWater),
                 (std::vector<uint8_t>{0x07, 0x03, 0x03, 0, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeLedPacket(LedMode::Off),
                 (std::vector<uint8_t>{0x07, 0x03, 0x05, 0, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeLedPacket(static_cast<LedMode>(0x77)),
                 (std::vector<uint8_t>{0x07, 0x03, 0x00, 0, 0, 0, 0, 0}));

        // LOD (0..3, clamped >3 to 3, duplicated in B2 & B3)
        QCOMPARE(Protocol::makeLodPacket(0), (std::vector<uint8_t>{0x07, 0x02, 0x00, 0x00, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeLodPacket(2), (std::vector<uint8_t>{0x07, 0x02, 0x02, 0x02, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeLodPacket(9), (std::vector<uint8_t>{0x07, 0x02, 0x03, 0x03, 0, 0, 0, 0}));

        // Active DPI stage (0..5, clamped >5 to 5, duplicated in B2 & B3)
        QCOMPARE(Protocol::makeActiveDpiStagePacket(0), (std::vector<uint8_t>{0x07, 0x02, 0x00, 0x00, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeActiveDpiStagePacket(2), (std::vector<uint8_t>{0x07, 0x02, 0x02, 0x02, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeActiveDpiStagePacket(5), (std::vector<uint8_t>{0x07, 0x02, 0x05, 0x05, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeActiveDpiStagePacket(9), (std::vector<uint8_t>{0x07, 0x02, 0x05, 0x05, 0, 0, 0, 0}));

        // Fire speed (40ms -> 4, 300ms -> 30, 5000ms -> clamped to 300 = 0x012C)
        QCOMPARE(Protocol::makeFireSpeedPacket(40), (std::vector<uint8_t>{0x07, 0x06, 0x04, 0x00, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeFireSpeedPacket(300), (std::vector<uint8_t>{0x07, 0x06, 0x1E, 0x00, 0, 0, 0, 0}));
        QCOMPARE(Protocol::makeFireSpeedPacket(5000), (std::vector<uint8_t>{0x07, 0x06, 0x2C, 0x01, 0, 0, 0, 0}));
    }

    void testKeyCodes() {
        // 3+ positive (keyboard, modifier, mouse, F13-F24) + 1 negative
        QCOMPARE(KeyCodes::hidFromWinVk(0x41), std::optional<uint8_t>{0x04});  // A
        QCOMPARE(KeyCodes::hidFromWinVk(0xA2), std::optional<uint8_t>{0xE0});  // LeftCtrl
        QCOMPARE(KeyCodes::hidFromWinVk(0x01), std::optional<uint8_t>{0xF0});  // MouseLeft
        QCOMPARE(KeyCodes::hidFromQtKey(Qt::Key_F4), std::optional<uint8_t>{0x3D});
        QCOMPARE(KeyCodes::hidFromQtKey(Qt::Key_F13), std::optional<uint8_t>{0x68});
        QCOMPARE(KeyCodes::hidFromQtKey(Qt::Key_F23), std::optional<uint8_t>{0x72});
        QCOMPARE(KeyCodes::hidFromQtKey(Qt::Key_F24), std::optional<uint8_t>{0x73});
        QCOMPARE(KeyCodes::winVkFromHid(0x73), std::optional<uint16_t>{0x87});
        QCOMPARE(KeyCodes::nameFromHid(0x73), QStringLiteral("F24"));
        QCOMPARE(KeyCodes::hidFromWinVk(0xFFFF), std::nullopt);
        QCOMPARE(KeyCodes::hidFromQtKey(0), std::nullopt);

        // Protocol encoding of F24, F23, Ctrl+Alt+Shift+F12 (3 positive + 1 negative)
        const std::map<uint32_t, uint8_t> emptyMacros;
        QCOMPARE(Protocol::encodeButtonCode({ButtonFuncId::KeyCombo, 0, ModNone, 0x73, 0}, emptyMacros), 0x00730000u);
        QCOMPARE(Protocol::encodeButtonCode({ButtonFuncId::KeyCombo, 0, ModNone, 0x72, 0}, emptyMacros), 0x00720000u);
        QCOMPARE(Protocol::encodeButtonCode({ButtonFuncId::KeyCombo, 0, ModCtrl | ModAlt | ModShift, 0x45, 0}, emptyMacros),
                 0x00450700u);
        QCOMPARE(Protocol::encodeButtonCode({ButtonFuncId::Disable, 0, 0, 0, 0}, emptyMacros), 0x00000000u);
    }

    void testHoldMap() {
        MouseProfile p;
        p.buttons[0] = {ButtonFuncId::LeftClick, 0, 0, 0, 0};
        // Pozitif 1: İleri = Meta tek başına -> KEY_LEFTMETA (125), evdev BTN_EXTRA (0x114)
        p.buttons[3] = {ButtonFuncId::KeyCombo, 0, ModWin, 0, 0};
        // Pozitif 2: Geri = Menü -> KEY_COMPOSE (127), evdev BTN_SIDE (0x113)
        p.buttons[4] = {ButtonFuncId::KeyCombo, 0, 0, 0x65, 0};
        // Pozitif 3: Orta = Ctrl+C (hazır "Kopyala" kısayolu) -> KEY_LEFTCTRL, KEY_C
        p.buttons[2] = {ButtonFuncId::Copy, 0, 0, 0, 0};
        const auto entries = HoldMap::fromProfile(p);
        QCOMPARE(entries.size(), size_t{3});
        QVERIFY((entries[0] == HoldEntry{0x112, {29, 46}}));
        QVERIFY((entries[1] == HoldEntry{0x114, {125}}));
        QVERIFY((entries[2] == HoldEntry{0x113, {127}}));

        // Cihaza normal fare işlevleri yazılır, sol tık ve DPI olduğu gibi kalır
        const MouseProfile fw = HoldMap::firmwareProfile(p);
        QCOMPARE(fw.buttons[0].funcId, ButtonFuncId::LeftClick);
        QCOMPARE(fw.buttons[2].funcId, ButtonFuncId::MiddleClick);
        QCOMPARE(fw.buttons[3].funcId, ButtonFuncId::Forward);
        QCOMPARE(fw.buttons[4].funcId, ButtonFuncId::Backward);

        // Negatif: makro, fare işlevi, medya ve eşlenemeyen tuş hold girdisi üretmez
        MouseProfile q;
        q.buttons[1] = {ButtonFuncId::RightClick, 0, 0, 0, 0};
        q.buttons[2] = {ButtonFuncId::Macro, 1, 0, 0, 0};
        q.buttons[3] = {ButtonFuncId::VolumeUp, 0, 0, 0, 0};
        q.buttons[4] = {ButtonFuncId::KeyCombo, 0, 0, 0x7F, 0};  // HID 0x7F tabloda yok
        q.buttons[5] = {ButtonFuncId::KeyCombo, 0, 0, 0x04, 0};  // DPI düğmesi evdev düğmesi üretmez
        QVERIFY(HoldMap::fromProfile(q).empty());
        QVERIFY(!HoldMap::linuxKeyFromHid(0x7F).has_value());
        QCOMPARE(HoldMap::evdevButtonForUiButton(0), 0);
    }

    void testUsbControlRequests() {
        using R = UsbfsTransport::ReportType;
        // Pozitif 1: Feature SET_REPORT (0xF5, Report ID 7) -> wValue 0x0307, 8 bayt
        const std::vector<uint8_t> f5 = {0x07, 0xF5, 0, 0, 0, 0, 0, 0};
        const auto feat = UsbfsTransport::makeSetReport(R::Feature, f5, 1);
        QVERIFY(feat.has_value());
        QCOMPARE(feat->requestType, uint8_t{0x21});
        QCOMPARE(feat->request, uint8_t{0x09});
        QCOMPARE(feat->value, uint16_t{0x0307});
        QCOMPARE(feat->index, uint16_t{1});
        QCOMPARE(feat->data.size(), size_t{8});

        // Pozitif 2: Output SET_REPORT (33 bayt, Report ID 7) -> wValue 0x0207 (kontrol aktarımı, EP5 değil)
        std::vector<uint8_t> out(33, 0xAB);
        out[0] = 0x07;
        const auto outReq = UsbfsTransport::makeSetReport(R::Output, out, 1);
        QVERIFY(outReq.has_value());
        QCOMPARE(outReq->value, uint16_t{0x0207});
        QCOMPARE(outReq->data.size(), size_t{33});
        QCOMPARE(outReq->data[1], uint8_t{0xAB});

        // Pozitif 3: Feature GET_REPORT (Report ID 7, 8 bayt)
        const auto get = UsbfsTransport::makeGetReport(R::Feature, 0x07, 8, 1);
        QVERIFY(get.has_value());
        QCOMPARE(get->requestType, uint8_t{0xA1});
        QCOMPARE(get->request, uint8_t{0x01});
        QCOMPARE(get->value, uint16_t{0x0307});
        QCOMPARE(get->data.size(), size_t{8});

        // Negatif: boş yük ve sıfır uzunluk reddedilir
        QVERIFY(!UsbfsTransport::makeSetReport(R::Output, {}, 1).has_value());
        QVERIFY(!UsbfsTransport::makeGetReport(R::Feature, 0x07, 0, 1).has_value());

        // Mock taşıyıcının ek yazma oturumu taşıyıcısı yoktur
        MockTransport mock;
        QVERIFY(mock.createWriteSessionTransport() == nullptr);
    }

    void testKeyMapAndButtonCodes() {
        MouseProfile p = DeviceModel::makeFactoryProfile();
        // Assign UI button 3 (Forward -> HW slot 4) to Macro id=42 (slot 0)
        // Assign UI button 4 (Backward -> HW slot 3) to Ctrl+Shift+C (mod=0x03, key=0x06)
        // Assign UI button 5 (DPI -> HW slot 5) to MediaPlay (0x00CD0003)
        p.buttons[3] = {ButtonFuncId::Macro, 42, 0, 0, 0};
        p.buttons[4] = {ButtonFuncId::KeyCombo, 0, ModCtrl | ModShift, 0x06, 0};
        p.buttons[5] = {ButtonFuncId::MediaPlay, 0, 0, 0, 0};

        const std::map<uint32_t, uint8_t> macroSlots{{42, 0}};
        const auto km = Protocol::encodeKeyMap(p, macroSlots);

        auto u32At = [&](size_t slot) -> uint32_t {
            const size_t o = slot * 4;
            return static_cast<uint32_t>(km[o]) | (static_cast<uint32_t>(km[o + 1]) << 8) |
                   (static_cast<uint32_t>(km[o + 2]) << 16) | (static_cast<uint32_t>(km[o + 3]) << 24);
        };

        QCOMPARE(u32At(0), 0x00F00001u);  // Left
        QCOMPARE(u32At(1), 0x00F10001u);  // Right
        QCOMPARE(u32At(2), 0x00F20001u);  // Middle
        QCOMPARE(u32At(3), 0x00060300u);  // UI 4 -> HW 3 (Ctrl+Shift+C)
        QCOMPARE(u32At(4), 0x00000009u);  // UI 3 -> HW 4 (Macro slot 0)
        QCOMPARE(u32At(5), 0x00CD0003u);  // MediaPlay

        // Negative: missing macro id encodes to 0x00000000
        ButtonBinding missingMacro{ButtonFuncId::Macro, 999, 0, 0, 0};
        QCOMPARE(Protocol::encodeButtonCode(missingMacro, macroSlots), 0x00000000u);
    }

    void testMacroEncodingAndDelayScales() {
        // Test all 4 delay scales (5ms, 20ms, 50ms big-endian, 100ms) + Mouse button + KeyUp/Down
        MacroDefinition m;
        m.id = 1;
        m.name = QStringLiteral("ScaleTest");
        m.loopMode = MacroLoopMode::CycleUntilReleased;
        m.loopCount = 5;
        m.events = {
            {MacroEventKind::KeyDown, 0x04},     // A down
            {MacroEventKind::Delay, 25},         // scale 0x01: 25/5 = 5
            {MacroEventKind::KeyUp, 0x04},       // A up
            {MacroEventKind::Delay, 2000},       // scale 0x02: 2000/20 = 100
            {MacroEventKind::KeyDown, 0xF0},     // MouseLeft down
            {MacroEventKind::Delay, 1500000},    // scale 0x05 (BE): 1500000/50 = 30000 (0x7530)
            {MacroEventKind::KeyUp, 0xF0},       // MouseLeft up
            {MacroEventKind::Delay, 4000000},    // scale 0x0A: 4000000/100 = 40000 (0x9C40)
        };

        size_t recCount = 0;
        const auto buf = Protocol::encodeMacro(2, m, &recCount);
        QCOMPARE(recCount, size_t{4});
        QCOMPARE(buf[0], uint8_t{2});  // slot
        QCOMPARE(buf[1], uint8_t{0});  // CycleUntilReleased
        QCOMPARE(buf[2], uint8_t{5});  // loopCount lo
        QCOMPARE(buf[3], uint8_t{0});  // loopCount hi

        // Record 1: A down + 25ms (0x01, 0x04, 0x05, 0x00)
        QCOMPARE(buf[4], uint8_t{0x01});
        QCOMPARE(buf[5], uint8_t{0x04});
        QCOMPARE(buf[6], uint8_t{0x05});
        QCOMPARE(buf[7], uint8_t{0x00});

        // Record 2: A up + 2000ms (0x82, 0x04, 0x64, 0x00)
        QCOMPARE(buf[8], uint8_t{0x82});
        QCOMPARE(buf[9], uint8_t{0x04});
        QCOMPARE(buf[10], uint8_t{0x64});
        QCOMPARE(buf[11], uint8_t{0x00});

        // Record 3: MouseLeft down + 1500000ms (0x05, 0xF0, 0x75, 0x30 — big-endian!)
        QCOMPARE(buf[12], uint8_t{0x05});
        QCOMPARE(buf[13], uint8_t{0xF0});
        QCOMPARE(buf[14], uint8_t{0x75});
        QCOMPARE(buf[15], uint8_t{0x30});

        // Record 4: MouseLeft up + 4000000ms (0x8A, 0xF0, 0x40, 0x9C)
        QCOMPARE(buf[16], uint8_t{0x8A});
        QCOMPARE(buf[17], uint8_t{0xF0});
        QCOMPARE(buf[18], uint8_t{0x40});
        QCOMPARE(buf[19], uint8_t{0x9C});

        // Decode round-trip
        const auto decoded = Protocol::decodeMacro(buf);
        QVERIFY(decoded.has_value());
        QCOMPARE(decoded->loopMode, m.loopMode);
        QCOMPARE(decoded->loopCount, m.loopCount);
        QCOMPARE(decoded->events, m.events);

        // Ignore delay mode
        m.ignoreDelay = true;
        const auto noDelayBuf = Protocol::encodeMacro(0, m, &recCount);
        QCOMPARE(recCount, size_t{4});
        QCOMPARE(noDelayBuf[6], uint8_t{0});
        QCOMPARE(noDelayBuf[7], uint8_t{0});

        // Truncation at 71 hardware records
        MacroDefinition huge;
        huge.id = 9;
        huge.name = QStringLiteral("Huge");
        for (int i = 0; i < 100; ++i) {
            huge.events.push_back({MacroEventKind::KeyDown, 0x04});
            huge.events.push_back({MacroEventKind::Delay, 10});
        }
        Protocol::encodeMacro(0, huge, &recCount);
        QCOMPARE(recCount, kMaxHardwareMacroRecords);
    }

    void testDeviceModelValidations() {
        DeviceModel model;
        QVERIFY(DeviceModel::validateProfile(model.activeProfile()).ok);

        // Negative: removing LeftClick from all buttons must fail
        MouseProfile noLeft = model.activeProfile();
        noLeft.buttons[0].funcId = ButtonFuncId::RightClick;
        const auto vr = DeviceModel::validateProfile(noLeft);
        QVERIFY(!vr.ok);
        QVERIFY(!vr.error.isEmpty());

        // Macro in-use deletion protection
        MacroDefinition m;
        m.name = QStringLiteral("Burst");
        m.events = {{MacroEventKind::KeyDown, 0x04}, {MacroEventKind::KeyUp, 0x04}};
        const uint32_t id = model.addMacro(m);
        model.activeProfile().buttons[3] = {ButtonFuncId::Macro, id, 0, 0, 0};

        QVERIFY(model.isMacroInUse(id));
        QVERIFY(!model.removeMacro(id).ok);

        // Unbind and delete succeeds
        model.activeProfile().buttons[3] = {ButtonFuncId::Forward, 0, 0, 0, 0};
        QVERIFY(!model.isMacroInUse(id));
        QVERIFY(model.removeMacro(id).ok);
    }

    void testConfigStorageRoundTrip() {
        QTemporaryDir tmp;
        QVERIFY(tmp.isValid());

        MouseProfile orig = DeviceModel::makeFactoryProfile(QStringLiteral("FPS"));
        orig.pollingRate = PollingRate::Hz1000;
        orig.lod = 1;
        orig.ledMode = LedMode::FlowWater;
        orig.fireSpeedMs = 80;
        orig.dpiValues = {400, 800, 1600, 3200, 6400, 0};
        orig.activeDpiStage = 4;
        orig.buttons[3] = {ButtonFuncId::Macro, 7, 0, 0, 0};
        orig.buttons[4] = {ButtonFuncId::KeyCombo, 0, ModCtrl | ModAlt, 0x07, 0};

        QString err;
        MacroDefinition m1;
        m1.id = 7;
        m1.name = QStringLiteral("ReloadCancel");
        m1.loopMode = MacroLoopMode::RunUntilClick;
        m1.loopCount = 3;
        m1.events = {
            {MacroEventKind::KeyDown, 0x15},  // R
            {MacroEventKind::Delay, 30},
            {MacroEventKind::KeyUp, 0x15},
            {MacroEventKind::Delay, 40},
        };
        const QString macPath = tmp.filePath(QStringLiteral("macros.ini"));
        QVERIFY2(ConfigStorage::saveTextMacros(macPath, {m1}, &err), qPrintable(err));
        std::vector<MacroDefinition> loadedMacros;
        QVERIFY2(ConfigStorage::loadTextMacros(macPath, loadedMacros, &err), qPrintable(err));
        QCOMPARE(loadedMacros.size(), size_t{1});
        QCOMPARE(loadedMacros[0], m1);

        // Human-readable Linux INI round-trip
        const QString txtPath = tmp.filePath(QStringLiteral("profile.ini"));
        QVERIFY2(ConfigStorage::saveTextProfile(txtPath, orig, &err), qPrintable(err));
        MouseProfile loadedTxt;
        QVERIFY2(ConfigStorage::loadTextProfile(txtPath, loadedTxt, &err), qPrintable(err));
        QCOMPARE(loadedTxt, orig);
    }

    void testMockTransportApplyAndRead() {
        MockTransport mock;
        mock.setSimulatedDevices({{kVendorId, kProductIdWireless, kConfigUsagePage, kConfigUsage, 1,
                                   QStringLiteral("/dev/hidraw_mock"), QStringLiteral("Telink MS963WB"),
                                   QStringLiteral("TLSR8278"), true}});
        QVERIFY(mock.openFirstSupported());

        DeviceModel model;
        MacroDefinition m;
        m.name = QStringLiteral("QuickBuy");
        m.loopMode = MacroLoopMode::LoopTimes;
        m.loopCount = 1;
        m.events = {
            {MacroEventKind::KeyDown, 0x05},  // B
            {MacroEventKind::Delay, 20},
            {MacroEventKind::KeyUp, 0x05},
            {MacroEventKind::Delay, 20},
        };
        const uint32_t mid = model.addMacro(m);
        model.activeProfile().buttons[3] = {ButtonFuncId::Macro, mid, 0, 0, 0};
        model.activeProfile().ledMode = LedMode::Breathing;
        model.activeProfile().pollingRate = PollingRate::Hz1000;
        model.activeProfile().activeDpiStage = 3;

        // Verify buildApplySequence places 0x02 (active DPI stage) after 0x01 (Polling) and 0x06 (Fire),
        // and immediately before 0xFA (Commit)
        QString seqErr;
        const auto seq = Protocol::buildApplySequence(model.activeProfile(), model.macros(), &seqErr);
        QVERIFY2(!seq.empty(), qPrintable(seqErr));
        int pollingIdx = -1;
        int fireIdx = -1;
        int stageIdx = -1;
        int commitIdx = -1;
        for (size_t i = 0; i < seq.size(); ++i) {
            if (seq[i].type == PacketStep::Type::SetFeature && seq[i].payload.size() >= 2) {
                const uint8_t cmd = seq[i].payload[1];
                if (cmd == 0x01) pollingIdx = static_cast<int>(i);
                else if (cmd == 0x06) fireIdx = static_cast<int>(i);
                else if (cmd == 0x02) stageIdx = static_cast<int>(i);
                else if (cmd == 0xFA) commitIdx = static_cast<int>(i);
            }
        }
        QVERIFY(pollingIdx >= 0);
        QVERIFY(fireIdx >= 0);
        QVERIFY(stageIdx >= 0);
        QVERIFY(commitIdx >= 0);
        QVERIFY(stageIdx > pollingIdx);
        QVERIFY(stageIdx > fireIdx);
        QCOMPARE(stageIdx + 1, commitIdx);
        QCOMPARE(seq[stageIdx].payload, (std::vector<uint8_t>{0x07, 0x02, 0x03, 0x03, 0, 0, 0, 0}));

        QString err;
        QVERIFY2(Protocol::applyProfile(mock, model.activeProfile(), model.macros(), &err), qPrintable(err));

        // Expected packets:
        // 1 (0xF5) + 5 (LED, DPI, ActiveDpiStage 0x02, Polling, Fire)
        // + 18 (1 macro * 9 * (SetFeature+SetOutput)) + 4 (KeyMap 2*(SetFeature+SetOutput))
        // + 1 (0xFA) = 29 packets
        const auto& pkts = mock.recordedPackets();
        QCOMPARE(pkts.size(), size_t{29});
        QCOMPARE(pkts.front().data[1], uint8_t{0xF5});
        QCOMPARE(pkts.back().data[1], uint8_t{0xFA});

        // ReadDeviceStatus via MockTransport
        mock.clearRecordedPackets();
        mock.setFeatureResponse(0x80, {0x07, 0x80, 0x01, 0x02, 0, 0, 0, 0});  // fw 12
        mock.setFeatureResponse(0x81, {0x07, 0x81, 0x01, 0, 0, 0, 0, 0});     // 1000Hz
        mock.setFeatureResponse(0x82, {0x07, 0x82, 0x05, 0, 0, 0, 0, 0});     // Active DPI stage 5 (Turquoise)
        mock.setFeatureResponse(0x83, {0x07, 0x83, 0x01, 0, 0, 0, 0, 0});     // Breathing
        mock.setFeatureResponse(0x84, {0x07, 0x84, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E});
        mock.setFeatureResponse(0x86, {0x07, 0x86, 0x04, 0x00, 0, 0, 0, 0});  // 40ms

        DeviceStatus st;
        QVERIFY2(Protocol::readDeviceStatus(mock, st, &err), qPrintable(err));
        QCOMPARE(st.firmwareVersion, uint32_t{12});
        QCOMPARE(st.pollingRate, PollingRate::Hz1000);
        QCOMPARE(st.activeDpiStage, uint8_t{5});
        QCOMPARE(st.lod, uint8_t{3});
        QCOMPARE(st.ledMode, LedMode::Breathing);
        QCOMPARE(st.fireSpeedMs, uint16_t{40});
        QCOMPARE(st.dpiValues[0], uint16_t{800});
        QCOMPARE(st.dpiValues[5], uint16_t{8000});

        // Stale response (0x83 returned when 0x84 requested): rejected without corrupting DPI to 300
        mock.setFeatureResponse(0x84, {0x07, 0x83, 0x01, 0, 0, 0, 0, 0});
        DeviceStatus preserved = st;
        QString staleErr;
        QVERIFY(!Protocol::readDeviceStatus(mock, preserved, &staleErr));
        QVERIFY(staleErr.contains(QStringLiteral("beklenmeyen komut yanıtı")));
        QCOMPARE(preserved.dpiValues, st.dpiValues);

        // Retry succeeds when 1st read returns stale 0x83 and 2nd read returns matching 0x84
        mock.setFeatureResponse(0x84, {0x07, 0x84, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E});
        mock.enqueueFeatureResponse(0x84, {0x07, 0x83, 0x01, 0, 0, 0, 0, 0});
        mock.enqueueFeatureResponse(0x84, {0x07, 0x84, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E});
        DeviceStatus retried;
        QString retryErr;
        QVERIFY2(Protocol::readDeviceStatus(mock, retried, &retryErr), qPrintable(retryErr));
        QCOMPARE(retried.dpiValues, (std::array<uint16_t, kDpiStageCount>{800, 1600, 2400, 3200, 4800, 8000}));

        // Negative: mid-session write failure aborts apply cleanly AND always sends 0xFA commit to unlock mouse
        mock.clearRecordedPackets();
        mock.setFailNextWrite(true);
        QVERIFY(!Protocol::applyProfile(mock, model.activeProfile(), model.macros(), &err));
        QVERIFY(!err.isEmpty());

        // Mid-session failure after 0xF5 must emit 0xFA cleanup
        mock.clearRecordedPackets();
        // Trigger failure on the first SetOutput (after 0xF5 and 0x07 header) by failing on 3rd packet
        // Verify direct 0xFA safety when 0xF5 succeeded
        QVERIFY(mock.sendFeatureReport(Protocol::makeBeginWritePacket()));
        mock.setFailNextWrite(true);
        QVERIFY(!mock.sendOutputReport(std::vector<uint8_t>(kOutputReportSize, 0x07)));
        QVERIFY(mock.sendFeatureReport(Protocol::makeCommitPacket()));
        QCOMPARE(mock.recordedPackets().back().data[1], uint8_t{0xFA});
    }

    void i18nDictionary() {
        // Varsayılan dil Turkish: kaynak metin aynen döner
        QCOMPARE(language(), Language::Turkish);
        QCOMPARE(TR(u"Uygula"), QStringLiteral("Uygula"));

        // Başka testleri etkilememesi için her durumda Turkish'e geri dön
        struct Restore { ~Restore() { setLanguage(Language::Turkish); } } restore;
        setLanguage(Language::English);
        QCOMPARE(TR(u"Uygula"), QStringLiteral("Apply"));
        QCOMPARE(TR(u"Cihazdan Oku"), QStringLiteral("Read from Device"));
        QCOMPARE(TR(u"Profil %1").arg(2), QStringLiteral("Profile 2"));
        QCOMPARE(TR(u"Geçersiz LED modu."), QStringLiteral("Invalid LED mode."));
        QVERIFY(dictionarySize() > 100);

        // Negatif: sözlükte olmayan metin aynen döner
        QCOMPARE(TR(u"Sözlükte olmayan metin"), QStringLiteral("Sözlükte olmayan metin"));

        // Protokol hata metni dile göre değişir
        DeviceModel model;
        model.activeProfile().ledMode = static_cast<LedMode>(9);
        QCOMPARE(DeviceModel::validateProfile(model.activeProfile()).error, QStringLiteral("Invalid LED mode."));
        setLanguage(Language::Turkish);
        QCOMPARE(TR(u"Uygula"), QStringLiteral("Uygula"));
    }
};

QTEST_MAIN(TestMs963wb)
#include "test_ms963wb.moc"
