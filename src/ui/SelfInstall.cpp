// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/SelfInstall.hpp"
#include "core/I18n.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QProcess>
#include <QSettings>
#include <QStandardPaths>
#include <QVersionNumber>

namespace ms963wb {

namespace {

QString dataDir() { return QDir::homePath() + QStringLiteral("/.local/share"); }
QString desktopPath() { return dataDir() + QStringLiteral("/applications/havit-ms963wb.desktop"); }
QString iconPath() { return dataDir() + QStringLiteral("/icons/hicolor/scalable/apps/havit-ms963wb.svg"); }
QString metaPath() { return dataDir() + QStringLiteral("/havit-ms963wb/install.ini"); }

QString bundledIcon() {
    return QCoreApplication::applicationDirPath() +
           QStringLiteral("/../share/icons/hicolor/scalable/apps/havit-ms963wb.svg");
}

bool copyReplace(const QString& src, const QString& dst, QString* error) {
    QDir().mkpath(QFileInfo(dst).absolutePath());
    const QString tmp = dst + QStringLiteral(".new");
    QFile::remove(tmp);
    if (!QFile::copy(src, tmp)) {
        if (error) *error = TR(u"Kopyalanamadı: %1").arg(dst);
        return false;
    }
    QFile::setPermissions(tmp, QFileDevice::ReadOwner | QFileDevice::WriteOwner | QFileDevice::ExeOwner |
                                   QFileDevice::ReadGroup | QFileDevice::ExeGroup |
                                   QFileDevice::ReadOther | QFileDevice::ExeOther);
    // rename(2) açık dosya üzerinde de çalışır; eski sürüm kapanana kadar çalışmaya devam eder.
    if (::rename(QFile::encodeName(tmp).constData(), QFile::encodeName(dst).constData()) != 0) {
        QFile::remove(tmp);
        if (error) *error = TR(u"Güncellenemedi: %1").arg(dst);
        return false;
    }
    return true;
}

void runSystemctl(const QStringList& args) {
    QProcess p;
    p.start(QStringLiteral("systemctl"), QStringList{QStringLiteral("--user")} + args);
    p.waitForFinished(4000);
}

}  // namespace

int SelfInstall::compareVersions(const QString& a, const QString& b) {
    return QVersionNumber::compare(QVersionNumber::fromString(a), QVersionNumber::fromString(b));
}

QString SelfInstall::appImagePath() {
    return QString::fromLocal8Bit(qgetenv("APPIMAGE"));
}

QString SelfInstall::installedPath() {
    return dataDir() + QStringLiteral("/havit-ms963wb/Havit-MS963WB.AppImage");
}

QString SelfInstall::installedVersion() {
    if (!QFileInfo::exists(installedPath())) return {};
    return QSettings(metaPath(), QSettings::IniFormat).value(QStringLiteral("Version")).toString();
}

SelfInstall::State SelfInstall::state(const QString& runningVersion) {
    const QString self = appImagePath();
    if (self.isEmpty() || !QFileInfo::exists(self)) return State::NotAppImage;
    if (QFileInfo(self).canonicalFilePath() == QFileInfo(installedPath()).canonicalFilePath())
        return State::RunningInstalled;
    if (!QFileInfo::exists(installedPath())) return State::NotInstalled;
    const QString v = installedVersion();
    const int c = v.isEmpty() ? -1 : compareVersions(v, runningVersion);
    return c < 0 ? State::InstalledOlder : c == 0 ? State::InstalledSame : State::InstalledNewer;
}

bool SelfInstall::install(const QString& runningVersion, QString* error) {
    const QString self = appImagePath();
    if (self.isEmpty() || !QFileInfo::exists(self)) {
        if (error) *error = TR(u"Uygulama AppImage olarak çalışmıyor.");
        return false;
    }
    if (!copyReplace(self, installedPath(), error)) return false;

    if (QFileInfo::exists(bundledIcon())) {
        QDir().mkpath(QFileInfo(iconPath()).absolutePath());
        QFile::remove(iconPath());
        QFile::copy(bundledIcon(), iconPath());
    }
    QDir().mkpath(QFileInfo(desktopPath()).absolutePath());
    QFile f(desktopPath());
    if (!f.open(QIODevice::WriteOnly | QIODevice::Truncate | QIODevice::Text)) {
        if (error) *error = TR(u"Menü kısayolu yazılamadı.");
        return false;
    }
    f.write(QStringLiteral(
                "[Desktop Entry]\nType=Application\nName=MS963WB for Linux\n"
                "Comment=Unofficial community software for the MS963WB mouse\n"
                "Exec=\"%1\"\nIcon=havit-ms963wb\nTerminal=false\n"
                "Categories=Settings;HardwareSettings;\nKeywords=mouse;ms963wb;macro;dpi;led;gaming;\n")
                .arg(installedPath()).toUtf8());
    f.close();

    QSettings meta(metaPath(), QSettings::IniFormat);
    meta.setValue(QStringLiteral("Version"), runningVersion);
    meta.sync();
    return true;
}

bool SelfInstall::uninstall(const QString& configDir, bool removeSettings, QString* error) {
    // systemd yalnızca bu kullanıcının dizininde servis dosyası varsa çağrılır.
    const QString unit = QDir::homePath() + QStringLiteral("/.config/systemd/user/havit-hold.service");
    if (QFileInfo::exists(unit)) {
        runSystemctl({QStringLiteral("disable"), QStringLiteral("--now"), QStringLiteral("havit-hold.service")});
        QFile::remove(unit);
        runSystemctl({QStringLiteral("daemon-reload")});
    }
    QFile::remove(QDir::homePath() + QStringLiteral("/.local/bin/havit-hold"));

    bool ok = true;
    for (const QString& p : {installedPath(), desktopPath(), iconPath(), metaPath()}) {
        if (QFileInfo::exists(p) && !QFile::remove(p)) ok = false;
    }
    QDir().rmdir(QFileInfo(installedPath()).absolutePath());
    if (removeSettings && !QDir(configDir).removeRecursively()) ok = false;
    if (!ok && error) *error = TR(u"Bazı dosyalar silinemedi.");
    return ok;
}

}  // namespace ms963wb
