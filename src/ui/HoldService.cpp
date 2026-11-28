// SPDX-License-Identifier: AGPL-3.0-only
#include "ui/HoldService.hpp"
#include "core/I18n.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QProcess>
#include <QStandardPaths>

namespace ms963wb {

namespace {

constexpr int kProcTimeoutMs = 4000;

QString findHelperSource() {
    const QString beside = QCoreApplication::applicationDirPath() + QStringLiteral("/havit-hold");
    if (QFileInfo(beside).isExecutable()) return beside;
    return QStandardPaths::findExecutable(QStringLiteral("havit-hold"));
}

bool runSystemctl(const QStringList& args) {
    QProcess p;
    p.start(QStringLiteral("systemctl"), QStringList{QStringLiteral("--user")} + args);
    return p.waitForFinished(kProcTimeoutMs) && p.exitStatus() == QProcess::NormalExit && p.exitCode() == 0;
}

// Kurulu kopya kaynakla aynı değilse kopyala; kopyalandıysa true döner.
bool installHelper(const QString& src, const QString& dst, bool* copied) {
    *copied = false;
    const QFileInfo s(src), d(dst);
    if (d.exists() && d.size() == s.size() && d.lastModified() >= s.lastModified()) return true;
    QDir().mkpath(d.absolutePath());
    QFile::remove(dst);  // çalışan ikili dosyanın üzerine yazılamaz, önce kaldır
    if (!QFile::copy(src, dst)) return false;
    QFile::setPermissions(dst, QFileDevice::ReadOwner | QFileDevice::WriteOwner | QFileDevice::ExeOwner |
                                   QFileDevice::ReadGroup | QFileDevice::ExeGroup |
                                   QFileDevice::ReadOther | QFileDevice::ExeOther);
    *copied = true;
    return true;
}

bool writeUnit(const QString& unitPath, const QString& exec) {
    QDir().mkpath(QFileInfo(unitPath).absolutePath());
    QFile f(unitPath);
    if (!f.open(QIODevice::WriteOnly | QIODevice::Truncate | QIODevice::Text)) return false;
    const QString text = QStringLiteral(
        "[Unit]\n"
        "Description=Havit MS963WB yan dugmeler icin gercek basili tutma (resmi olmayan topluluk yazilimi)\n\n"
        "[Service]\nExecStart=%1\nRestart=on-failure\nRestartSec=3\n\n"
        "[Install]\nWantedBy=default.target\n").arg(exec);
    const bool ok = f.write(text.toUtf8()) >= 0;
    return f.flush() && ok;
}

}  // namespace

bool HoldService::sync(const QString& configDir, const std::vector<HoldEntry>& entries, QString* message) {
    QString err;
    if (!HoldMap::save(QDir(configDir).filePath(QStringLiteral("hold.ini")), entries, &err)) {
        if (message) *message = TR(u"Tuş tutma ayarı yazılamadı: %1").arg(err);
        return false;
    }
    if (entries.empty()) {
        return true;  // yardımcı (çalışıyorsa) ayarı boş görüp fareyi serbest bırakır
    }

    const QString src = findHelperSource();
    if (src.isEmpty()) {
        if (message) *message = TR(u"havit-hold yardımcısı bulunamadı; basılı tutma çalışmaz.");
        return false;
    }
    const QString dst = QDir::homePath() + QStringLiteral("/.local/bin/havit-hold");
    bool copied = false;
    if (!installHelper(src, dst, &copied)) {
        if (message) *message = TR(u"havit-hold kurulamadı: %1").arg(dst);
        return false;
    }
    const QString unit = QDir::homePath() + QStringLiteral("/.config/systemd/user/havit-hold.service");
    if (!writeUnit(unit, dst)) {
        if (message) *message = TR(u"havit-hold servisi yazılamadı.");
        return false;
    }
    if (runSystemctl({QStringLiteral("daemon-reload")}) &&
        runSystemctl({QStringLiteral("enable"), QStringLiteral("--now"), QStringLiteral("havit-hold.service")})) {
        if (copied) runSystemctl({QStringLiteral("restart"), QStringLiteral("havit-hold.service")});
        return true;
    }
    // systemd kullanıcı servisi yoksa: oturum boyunca çalışacak şekilde ayrık süreç olarak başlat.
    QProcess probe;
    probe.start(QStringLiteral("pgrep"), {QStringLiteral("-x"), QStringLiteral("havit-hold")});
    probe.waitForFinished(kProcTimeoutMs);
    if (probe.exitCode() != 0) {
        QProcess::startDetached(dst, {});
    }
    return true;
}

bool HoldService::disable(const QString& configDir, QString* message) {
    QString err;
    if (!HoldMap::save(QDir(configDir).filePath(QStringLiteral("hold.ini")), {}, &err)) {
        if (message) *message = TR(u"Tuş tutma ayarı yazılamadı: %1").arg(err);
        return false;
    }
    const QString unit = QDir::homePath() + QStringLiteral("/.config/systemd/user/havit-hold.service");
    if (QFileInfo::exists(unit)) {
        runSystemctl({QStringLiteral("disable"), QStringLiteral("--now"), QStringLiteral("havit-hold.service")});
    }
    return true;
}

}  // namespace ms963wb
