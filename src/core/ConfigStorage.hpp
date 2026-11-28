// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/Types.hpp"

#include <QString>
#include <vector>

namespace ms963wb {

class DeviceModel;

class ConfigStorage {
public:
    // Human-readable Linux INI profile format
    static bool saveTextProfile(const QString& filePath, const MouseProfile& profile, QString* errorOut = nullptr);
    static bool loadTextProfile(const QString& filePath, MouseProfile& outProfile, QString* errorOut = nullptr);

    // Human-readable Linux INI macro library format
    static bool saveTextMacros(const QString& filePath,
                               const std::vector<MacroDefinition>& macros,
                               QString* errorOut = nullptr);
    static bool loadTextMacros(const QString& filePath,
                               std::vector<MacroDefinition>& outMacros,
                               QString* errorOut = nullptr);

    // Full local workspace persistence (~/.config/havit-ms963wb/)
    static QString defaultConfigDir();
    static bool saveWorkspace(const QString& dirPath, const DeviceModel& model, QString* errorOut = nullptr);
    static bool loadWorkspace(const QString& dirPath, DeviceModel& model, QString* errorOut = nullptr);
};

}  // namespace ms963wb
