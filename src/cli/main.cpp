// SPDX-License-Identifier: AGPL-3.0-only
#include "core/DeviceModel.hpp"
#include "core/HidApiTransport.hpp"
#include "core/Protocol.hpp"

#include <QCommandLineOption>
#include <QCommandLineParser>
#include <QCoreApplication>
#include <QTextStream>

using namespace ms963wb;

namespace {

QString pollingRateText(PollingRate r) {
    switch (r) {
        case PollingRate::Hz1000: return QStringLiteral("1000 Hz");
        case PollingRate::Hz500:  return QStringLiteral("500 Hz");
        case PollingRate::Hz250:  return QStringLiteral("250 Hz");
        case PollingRate::Hz125:  return QStringLiteral("125 Hz");
    }
    return QStringLiteral("Bilinmeyen");
}

QString ledModeText(LedMode m) {
    switch (m) {
        case LedMode::Neon:      return QStringLiteral("Neon");
        case LedMode::Breathing: return QStringLiteral("Breathing");
        case LedMode::Flicker:   return QStringLiteral("Flicker");
        case LedMode::FlowWater: return QStringLiteral("Flow Water");
        case LedMode::Ambilight: return QStringLiteral("Ambilight");
        case LedMode::Off:       return QStringLiteral("Off");
    }
    return QStringLiteral("Bilinmeyen");
}

}  // namespace

int main(int argc, char* argv[]) {
    QCoreApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("ms963wb-cli"));
    app.setApplicationVersion(QStringLiteral("0.1.0"));

    QCommandLineParser parser;
    parser.setApplicationDescription(QStringLiteral("Havit MS963WB HID tanı ve paket doğrulama aracı"));
    parser.addHelpOption();
    parser.addVersionOption();

    QCommandLineOption listOpt(QStringLiteral("list"), QStringLiteral("Bağlı MS963WB HID arayüzlerini listele"));
    QCommandLineOption infoOpt(QStringLiteral("info"), QStringLiteral("Bağlı cihazdan mevcut ayarları oku (salt-okunur)"));
    QCommandLineOption dumpOpt(QStringLiteral("dump-packets"), QStringLiteral("Örnek profil+makro için Apply paket sekansını yazdır (dry-run)"));

    parser.addOption(listOpt);
    parser.addOption(infoOpt);
    parser.addOption(dumpOpt);
    parser.process(app);

    QTextStream out(stdout);
    QTextStream err(stderr);

    if (!parser.isSet(listOpt) && !parser.isSet(infoOpt) && !parser.isSet(dumpOpt)) {
        parser.showHelp(0);
    }

    if (parser.isSet(listOpt)) {
        HidApiTransport transport;
        const auto devs = transport.enumerate();
        if (devs.empty()) {
            out << "Desteklenen Havit MS963WB cihazı bulunamadı (248a:5b49 / 248a:5b4a).\n";
            return 1;
        }
        bool configFound = false;
        bool configAccessible = false;
        for (const auto& d : devs) {
            const bool isCfg = (d.usagePage == kConfigUsagePage || d.interfaceNumber == 1);
            if (isCfg) {
                configFound = true;
                configAccessible = configAccessible || d.accessible;
            }
            out << QStringLiteral("%1:%2  iface=%3  usage_page=0x%4  path=%5  accessible=%6  name=\"%7\"  serial=\"%8\"%9\n")
                       .arg(d.vendorId, 4, 16, QLatin1Char('0'))
                       .arg(d.productId, 4, 16, QLatin1Char('0'))
                       .arg(d.interfaceNumber)
                       .arg(d.usagePage, 4, 16, QLatin1Char('0'))
                       .arg(d.path.isEmpty() ? QStringLiteral("-") : d.path)
                       .arg(d.accessible ? QStringLiteral("yes") : QStringLiteral("no"))
                       .arg(d.productName)
                       .arg(d.serialNumber)
                       .arg(isCfg ? QStringLiteral("  [CONFIG]") : QString());
        }
        if (configFound && !configAccessible) {
            out << "\nNot: Yapılandırma kanalı (UsagePage 0xFF01) tespit edildi ancak /dev/hidraw* erişim izni yok.\n"
                << "udev kuralını kurmak için:\n"
                << "  sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw\n";
        }
    }

    if (parser.isSet(infoOpt)) {
        HidApiTransport transport;
        if (!transport.openFirstSupported()) {
            err << "Hata: " << transport.lastError() << "\n";
            return 2;
        }
        DeviceStatus st;
        QString readErr;
        if (!Protocol::readDeviceStatus(transport, st, &readErr)) {
            err << "Okuma hatası: " << readErr << "\n";
            return 3;
        }
        out << "Firmware Version : " << st.firmwareVersion << "\n";
        out << "Polling Rate     : " << pollingRateText(st.pollingRate) << "\n";
        out << "LOD              : " << static_cast<int>(st.lod) << "\n";
        out << "LED Mode         : " << ledModeText(st.ledMode) << "\n";
        out << "Fire Speed       : " << st.fireSpeedMs << " ms\n";
        out << "DPI Stages       : ";
        for (size_t i = 0; i < kDpiStageCount; ++i) {
            if (i > 0) {
                out << ", ";
            }
            out << st.dpiValues[i];
        }
        out << "\n";
    }

    if (parser.isSet(dumpOpt)) {
        DeviceModel model;
        MacroDefinition demoMacro;
        demoMacro.name = QStringLiteral("DemoMacro");
        demoMacro.loopMode = MacroLoopMode::LoopTimes;
        demoMacro.loopCount = 2;
        demoMacro.events = {
            {MacroEventKind::KeyDown, 0x04},  // A down
            {MacroEventKind::Delay, 25},
            {MacroEventKind::KeyUp, 0x04},    // A up
            {MacroEventKind::Delay, 50},
        };
        const uint32_t mid = model.addMacro(demoMacro);
        auto profile = model.activeProfile();
        profile.buttons[3] = {ButtonFuncId::Macro, mid, 0, 0, 0};  // Forward -> DemoMacro

        QString errMsg;
        const auto steps = Protocol::buildApplySequence(profile, model.macros(), &errMsg);
        if (steps.empty()) {
            err << "Paket sekansı oluşturulamadı: " << errMsg << "\n";
            return 4;
        }
        out << QStringLiteral("Toplam %1 HID paketi (dry-run):\n").arg(steps.size());
        for (size_t i = 0; i < steps.size(); ++i) {
            const auto& s = steps[i];
            const QString kind = (s.type == PacketStep::Type::SetFeature)
                                     ? QStringLiteral("SET_FEATURE")
                                     : QStringLiteral("SET_OUTPUT ");
            out << QStringLiteral("[%1] %2 (%3B) %4  | %5\n")
                       .arg(i + 1, 2, 10, QLatin1Char('0'))
                       .arg(kind)
                       .arg(s.payload.size(), 2)
                       .arg(s.description, -38)
                       .arg(Protocol::formatHex(s.payload));
        }
    }

    return 0;
}
