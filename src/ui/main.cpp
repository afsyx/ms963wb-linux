// SPDX-License-Identifier: AGPL-3.0-only
#include "core/ConfigStorage.hpp"
#include "core/I18n.hpp"
#include "ui/MainWindow.hpp"

#include <QApplication>
#include <QCommandLineOption>
#include <QCommandLineParser>
#include <QElapsedTimer>
#include <QDir>
#include <QFile>
#include <QLocale>
#include <QSettings>
#include <QTextStream>
#include <QTimer>

namespace {

long readVmRssKb() {
    QFile f(QStringLiteral("/proc/self/status"));
    if (!f.open(QIODevice::ReadOnly)) return -1;
    const QString text = QString::fromUtf8(f.readAll());
    for (const QString& line : text.split(QLatin1Char('\n'))) {
        if (line.startsWith(QStringLiteral("VmRSS:"))) {
            const auto parts = line.simplified().split(QLatin1Char(' '));
            if (parts.size() >= 2) {
                return parts[1].toLong();
            }
        }
    }
    return -1;
}

// Kayıtlı dil seçimi (state.ini) varsa o; yoksa sistem dili İngilizce ise English, değilse Turkish.
ms963wb::Language detectLanguage() {
    const QDir dir(ms963wb::ConfigStorage::defaultConfigDir());
    const QSettings st(dir.filePath(QStringLiteral("state.ini")), QSettings::IniFormat);
    const QString saved = st.value(QStringLiteral("Language")).toString();
    if (saved == QLatin1String("en")) return ms963wb::Language::English;
    if (saved == QLatin1String("tr")) return ms963wb::Language::Turkish;
    return QLocale::system().language() == QLocale::English ? ms963wb::Language::English
                                                            : ms963wb::Language::Turkish;
}

}  // namespace

int main(int argc, char* argv[]) {
    QElapsedTimer startupTimer;
    startupTimer.start();

    QApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("havit-ms963wb"));
    app.setApplicationVersion(QStringLiteral(MS963WB_VERSION));
    ms963wb::setLanguage(detectLanguage());

    QCommandLineParser parser;
    parser.setApplicationDescription(TR(u"Havit MS963WB Qt6 Kontrol Uygulaması"));
    parser.addHelpOption();
    parser.addVersionOption();
    QCommandLineOption smokeOpt(QStringLiteral("smoke-test"),
                                TR(u"Pencereyi aç, başlangıç süresi ve bellek kullanımını yazıp çık"));
    parser.addOption(smokeOpt);
    parser.process(app);

    ms963wb::MainWindow window;
    window.show();

    if (parser.isSet(smokeOpt)) {
        QTimer::singleShot(150, &app, [&]() {
            const qint64 elapsedMs = startupTimer.elapsed();
            const long rssKb = readVmRssKb();
            QTextStream out(stdout);
            out << QStringLiteral("SMOKE_OK startup_ms=%1 rss_kb=%2 rss_mb=%3 size=%4x%5 status=\"%6\"\n")
                       .arg(elapsedMs)
                       .arg(rssKb)
                       .arg(static_cast<double>(rssKb) / 1024.0, 0, 'f', 1)
                       .arg(window.width())
                       .arg(window.height())
                       .arg(window.deviceStatusText());
            app.quit();
        });
    }

    return app.exec();
}
