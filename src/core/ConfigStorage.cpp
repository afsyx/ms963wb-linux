// SPDX-License-Identifier: AGPL-3.0-only
#include "core/ConfigStorage.hpp"
#include "core/I18n.hpp"
#include "core/DeviceModel.hpp"
#include "core/KeyCodes.hpp"
#include "core/Protocol.hpp"

#include <QDir>
#include <QFile>
#include <QSettings>
#include <QStandardPaths>
#include <algorithm>
#include <cstring>

namespace ms963wb {


bool ConfigStorage::saveTextProfile(const QString& filePath, const MouseProfile& profile, QString* errorOut) {
    QSettings ini(filePath, QSettings::IniFormat);
    ini.clear();
    ini.beginGroup(QStringLiteral("Profile"));
    ini.setValue(QStringLiteral("Name"), profile.name);
    ini.setValue(QStringLiteral("PollingRate"), static_cast<int>(profile.pollingRate));
    ini.setValue(QStringLiteral("LOD"), static_cast<int>(profile.lod));
    ini.setValue(QStringLiteral("FireSpeedMs"), static_cast<int>(profile.fireSpeedMs));
    ini.setValue(QStringLiteral("LedMode"), static_cast<int>(profile.ledMode));
    ini.endGroup();

    ini.beginGroup(QStringLiteral("DPI"));
    ini.setValue(QStringLiteral("activeDpiStage"),
                 static_cast<int>(std::min<uint8_t>(profile.activeDpiStage, static_cast<uint8_t>(kDpiStageCount - 1))));
    for (size_t i = 0; i < kDpiStageCount; ++i) {
        ini.setValue(QStringLiteral("Stage%1").arg(i + 1), static_cast<int>(profile.dpiValues[i]));
    }
    ini.endGroup();

    ini.beginGroup(QStringLiteral("Buttons"));
    for (size_t i = 0; i < kButtonCount; ++i) {
        const auto prefix = QStringLiteral("Button%1_").arg(i + 1);
        ini.setValue(prefix + QStringLiteral("FuncId"), static_cast<uint>(profile.buttons[i].funcId));
        ini.setValue(prefix + QStringLiteral("MacroId"), static_cast<uint>(profile.buttons[i].macroId));
        ini.setValue(prefix + QStringLiteral("ComboMods"), static_cast<uint>(profile.buttons[i].comboModifiers));
        ini.setValue(prefix + QStringLiteral("ComboKey"), static_cast<uint>(profile.buttons[i].comboHidKey));
        ini.setValue(prefix + QStringLiteral("CustomCode"), static_cast<uint>(profile.buttons[i].customCode));
    }
    ini.endGroup();
    ini.sync();
    if (ini.status() != QSettings::NoError) {
        if (errorOut) {
            *errorOut = TR(u"INI dosyası kaydedilemedi: %1").arg(filePath);
        }
        return false;
    }
    return true;
}

bool ConfigStorage::loadTextProfile(const QString& filePath, MouseProfile& outProfile, QString* errorOut) {
    if (!QFile::exists(filePath)) {
        if (errorOut) {
            *errorOut = TR(u"INI dosyası bulunamadı: %1").arg(filePath);
        }
        return false;
    }
    QSettings ini(filePath, QSettings::IniFormat);
    if (ini.status() != QSettings::NoError || !ini.childGroups().contains(QStringLiteral("Profile"))) {
        if (errorOut) {
            *errorOut = TR(u"Geçersiz metin profil INI dosyası: %1").arg(filePath);
        }
        return false;
    }

    MouseProfile p = DeviceModel::makeFactoryProfile();
    ini.beginGroup(QStringLiteral("Profile"));
    p.name = ini.value(QStringLiteral("Name"), p.name).toString();
    p.pollingRate = static_cast<PollingRate>(ini.value(QStringLiteral("PollingRate"), 2).toInt());
    p.lod = static_cast<uint8_t>(std::clamp(ini.value(QStringLiteral("LOD"), 2).toInt(), 0, 3));
    p.fireSpeedMs = static_cast<uint16_t>(std::clamp(ini.value(QStringLiteral("FireSpeedMs"), 40).toInt(), 10, 300));
    p.ledMode = static_cast<LedMode>(std::clamp(ini.value(QStringLiteral("LedMode"), 0).toInt(), 0, 5));
    ini.endGroup();

    ini.beginGroup(QStringLiteral("DPI"));
    p.activeDpiStage = static_cast<uint8_t>(
        std::clamp(ini.value(QStringLiteral("activeDpiStage"), static_cast<int>(p.activeDpiStage)).toInt(),
                   0, static_cast<int>(kDpiStageCount - 1)));
    for (size_t i = 0; i < kDpiStageCount; ++i) {
        p.dpiValues[i] = static_cast<uint16_t>(
            ini.value(QStringLiteral("Stage%1").arg(i + 1), p.dpiValues[i]).toInt());
    }
    ini.endGroup();

    ini.beginGroup(QStringLiteral("Buttons"));
    for (size_t i = 0; i < kButtonCount; ++i) {
        const auto prefix = QStringLiteral("Button%1_").arg(i + 1);
        p.buttons[i].funcId = static_cast<ButtonFuncId>(
            ini.value(prefix + QStringLiteral("FuncId"), static_cast<uint>(p.buttons[i].funcId)).toUInt());
        p.buttons[i].macroId = ini.value(prefix + QStringLiteral("MacroId"), 0u).toUInt();
        p.buttons[i].comboModifiers = static_cast<uint8_t>(ini.value(prefix + QStringLiteral("ComboMods"), 0u).toUInt());
        p.buttons[i].comboHidKey = static_cast<uint8_t>(ini.value(prefix + QStringLiteral("ComboKey"), 0u).toUInt());
        p.buttons[i].customCode = ini.value(prefix + QStringLiteral("CustomCode"), 0u).toUInt();
    }
    ini.endGroup();

    outProfile = p;
    return true;
}

bool ConfigStorage::saveTextMacros(const QString& filePath,
                                   const std::vector<MacroDefinition>& macros,
                                   QString* errorOut) {
    QSettings ini(filePath, QSettings::IniFormat);
    ini.clear();
    ini.beginWriteArray(QStringLiteral("Macros"), static_cast<int>(macros.size()));
    for (size_t i = 0; i < macros.size(); ++i) {
        const auto& m = macros[i];
        ini.setArrayIndex(static_cast<int>(i));
        ini.setValue(QStringLiteral("Id"), static_cast<uint>(m.id));
        ini.setValue(QStringLiteral("Name"), m.name);
        ini.setValue(QStringLiteral("LoopMode"), static_cast<int>(m.loopMode));
        ini.setValue(QStringLiteral("LoopCount"), static_cast<int>(m.loopCount));
        ini.setValue(QStringLiteral("IgnoreDelay"), m.ignoreDelay);
        ini.beginWriteArray(QStringLiteral("Events"), static_cast<int>(m.events.size()));
        for (size_t e = 0; e < m.events.size(); ++e) {
            ini.setArrayIndex(static_cast<int>(e));
            ini.setValue(QStringLiteral("Kind"), static_cast<uint>(m.events[e].kind));
            ini.setValue(QStringLiteral("Value"), static_cast<uint>(m.events[e].value));
        }
        ini.endArray();
    }
    ini.endArray();
    ini.sync();
    if (ini.status() != QSettings::NoError) {
        if (errorOut) {
            *errorOut = TR(u"Makro INI dosyası kaydedilemedi: %1").arg(filePath);
        }
        return false;
    }
    return true;
}

bool ConfigStorage::loadTextMacros(const QString& filePath,
                                   std::vector<MacroDefinition>& outMacros,
                                   QString* errorOut) {
    if (!QFile::exists(filePath)) {
        outMacros.clear();
        return true;
    }
    QSettings ini(filePath, QSettings::IniFormat);
    if (ini.status() != QSettings::NoError) {
        if (errorOut) {
            *errorOut = TR(u"Makro INI dosyası okunamadı: %1").arg(filePath);
        }
        return false;
    }

    std::vector<MacroDefinition> result;
    const int count = ini.beginReadArray(QStringLiteral("Macros"));
    result.reserve(static_cast<size_t>(std::max(0, count)));
    for (int i = 0; i < count; ++i) {
        ini.setArrayIndex(i);
        MacroDefinition m;
        m.id = ini.value(QStringLiteral("Id"), 0u).toUInt();
        m.name = ini.value(QStringLiteral("Name")).toString();
        const int lm = std::clamp(ini.value(QStringLiteral("LoopMode"), 2).toInt(), 0, 2);
        m.loopMode = static_cast<MacroLoopMode>(lm);
        m.loopCount = static_cast<uint16_t>(std::clamp(ini.value(QStringLiteral("LoopCount"), 1).toInt(), 1, 0xFFFD));
        m.ignoreDelay = ini.value(QStringLiteral("IgnoreDelay"), false).toBool();

        const int evCount = ini.beginReadArray(QStringLiteral("Events"));
        m.events.reserve(static_cast<size_t>(std::max(0, evCount)));
        for (int e = 0; e < evCount; ++e) {
            ini.setArrayIndex(e);
            const uint kind = ini.value(QStringLiteral("Kind"), 0u).toUInt();
            const uint val = ini.value(QStringLiteral("Value"), 0u).toUInt();
            if (kind == static_cast<uint>(MacroEventKind::KeyDown) ||
                kind == static_cast<uint>(MacroEventKind::KeyUp) ||
                kind == static_cast<uint>(MacroEventKind::Delay)) {
                m.events.push_back({static_cast<MacroEventKind>(kind), val});
            }
        }
        ini.endArray();
        if (m.id != 0) {
            result.push_back(std::move(m));
        }
    }
    ini.endArray();
    outMacros = std::move(result);
    return true;
}

QString ConfigStorage::defaultConfigDir() {
    const QString base = QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation);
    return QDir(base).filePath(QStringLiteral("havit-ms963wb"));
}

bool ConfigStorage::saveWorkspace(const QString& dirPath, const DeviceModel& model, QString* errorOut) {
    QDir dir(dirPath);
    if (!dir.exists() && !dir.mkpath(QStringLiteral("."))) {
        if (errorOut) {
            *errorOut = TR(u"Yapılandırma klasörü oluşturulamadı: %1").arg(dirPath);
        }
        return false;
    }

    for (size_t i = 0; i < kProfileCount; ++i) {
        const QString pFile = dir.filePath(QStringLiteral("profile%1.ini").arg(i + 1));
        if (!saveTextProfile(pFile, model.profile(i), errorOut)) {
            return false;
        }
    }
    if (!saveTextMacros(dir.filePath(QStringLiteral("macros.ini")), model.macros(), errorOut)) {
        return false;
    }

    QSettings state(dir.filePath(QStringLiteral("state.ini")), QSettings::IniFormat);
    state.setValue(QStringLiteral("ActiveProfile"), static_cast<int>(model.activeProfileIndex()));
    state.setValue(QStringLiteral("useHoldService"), model.useHoldService());
    state.sync();
    if (state.status() != QSettings::NoError) {
        if (errorOut) {
            *errorOut = TR(u"Durum dosyası kaydedilemedi.");
        }
        return false;
    }
    return true;
}

bool ConfigStorage::loadWorkspace(const QString& dirPath, DeviceModel& model, QString* errorOut) {
    QDir dir(dirPath);
    if (!dir.exists()) {
        return true;  // First run: keep factory defaults
    }

    for (size_t i = 0; i < kProfileCount; ++i) {
        const QString pFile = dir.filePath(QStringLiteral("profile%1.ini").arg(i + 1));
        if (QFile::exists(pFile)) {
            MouseProfile loaded;
            if (!loadTextProfile(pFile, loaded, errorOut)) {
                return false;
            }
            model.profile(i) = std::move(loaded);
        }
    }

    std::vector<MacroDefinition> macros;
    if (!loadTextMacros(dir.filePath(QStringLiteral("macros.ini")), macros, errorOut)) {
        return false;
    }
    model.setMacros(std::move(macros));

    const QString stateFile = dir.filePath(QStringLiteral("state.ini"));
    if (QFile::exists(stateFile)) {
        QSettings state(stateFile, QSettings::IniFormat);
        const int active = state.value(QStringLiteral("ActiveProfile"), 0).toInt();
        if (active >= 0 && static_cast<size_t>(active) < kProfileCount) {
            model.setActiveProfileIndex(static_cast<size_t>(active));
        }
        model.setUseHoldService(state.value(QStringLiteral("useHoldService"), true).toBool());
    }
    return true;
}

}  // namespace ms963wb
