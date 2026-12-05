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

QString holdUnitPath() { return QDir::homePath() + QStringLiteral("/.config/systemd/user/havit-hold.service"); }
QString bounceUnitPath() { return QDir::homePath() + QStringLiteral("/.config/systemd/user/havit-bounce.service"); }
QString bounceVirtualDevice() { return QStringLiteral("havit-bounce virtual mouse"); }

// Hold servisinin ExecStart satırı: bounce açıksa fiziksel fare yerine bounce'un sanal faresini dinler.
QString holdExecLine(const QString& helper) {
    if (QFileInfo::exists(bounceUnitPath())) return helper + QStringLiteral(" --dev \"") + bounceVirtualDevice() + QStringLiteral("\"");
    return helper;
}

bool writeUnit(const QString& unitPath, const QString& exec) {
    const bool bounce = unitPath.endsWith(QStringLiteral("havit-bounce.service"));
    const QString description = bounce
        ? QStringLiteral("Havit MS963WB orta tus cift basma (bounce) filtresi (resmi olmayan topluluk yazilimi)")
        : QStringLiteral("Havit MS963WB yan dugmeler icin gercek basili tutma (resmi olmayan topluluk yazilimi)");
    QDir().mkpath(QFileInfo(unitPath).absolutePath());
    QFile f(unitPath);
    if (!f.open(QIODevice::WriteOnly | QIODevice::Truncate | QIODevice::Text)) return false;
    const QString text = QStringLiteral(
        "[Unit]\n"
        "Description=%1\n\n"
        "[Service]\nExecStart=%2\nRestart=on-failure\nRestartSec=3\n\n"
        "[Install]\nWantedBy=default.target\n").arg(description, exec);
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
    if (!writeUnit(holdUnitPath(), holdExecLine(dst))) {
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
    if (QFileInfo::exists(holdUnitPath())) {
        runSystemctl({QStringLiteral("disable"), QStringLiteral("--now"), QStringLiteral("havit-hold.service")});
    }
    return true;
}

bool HoldService::bounceEnabled() {
    return QFileInfo::exists(bounceUnitPath());
}

bool HoldService::setBounce(bool enabled, QString* message) {
    if (!enabled) {
        runSystemctl({QStringLiteral("disable"), QStringLiteral("--now"), QStringLiteral("havit-bounce.service")});
        QFile::remove(bounceUnitPath());
        // Hold servisi artık fiziksel fareyi dinlemeli; yalnız çalışıyorsa yeniden başlat.
        if (QFileInfo::exists(holdUnitPath())) {
            writeUnit(holdUnitPath(), holdExecLine(QDir::homePath() + QStringLiteral("/.local/bin/havit-hold")));
            runSystemctl({QStringLiteral("daemon-reload")});
            runSystemctl({QStringLiteral("try-restart"), QStringLiteral("havit-hold.service")});
        }
        return true;
    }
    const QString src = findHelperSource();
    if (src.isEmpty()) {
        if (message) *message = TR(u"havit-hold yardımcısı bulunamadı; orta tuş filtresi kurulamadı.");
        return false;
    }
    const QString dst = QDir::homePath() + QStringLiteral("/.local/bin/havit-hold");
    bool copied = false;
    if (!installHelper(src, dst, &copied)) {
        if (message) *message = TR(u"havit-hold kurulamadı: %1").arg(dst);
        return false;
    }
    if (!writeUnit(bounceUnitPath(), dst + QStringLiteral(" --bounce-middle"))) {
        if (message) *message = TR(u"Orta tuş filtresi servisi yazılamadı.");
        return false;
    }
    runSystemctl({QStringLiteral("daemon-reload")});
    if (!runSystemctl({QStringLiteral("enable"), QStringLiteral("--now"), QStringLiteral("havit-bounce.service")})) {
        if (message) *message = TR(u"Orta tuş filtresi servisi başlatılamadı (systemd kullanıcı oturumu gerekli).");
        return false;
    }
    // Atama servisi varsa, sanal fareyi dinleyecek şekilde yeniden yaz ve yeniden başlat.
    if (QFileInfo::exists(holdUnitPath())) {
        writeUnit(holdUnitPath(), holdExecLine(dst));
        runSystemctl({QStringLiteral("daemon-reload")});
        runSystemctl({QStringLiteral("try-restart"), QStringLiteral("havit-hold.service")});
    }
    return true;
}

}  // namespace ms963wb
