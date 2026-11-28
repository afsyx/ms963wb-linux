// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/Types.hpp"

#include <QString>
#include <array>
#include <optional>
#include <vector>

namespace ms963wb {

class DeviceModel {
public:
    DeviceModel();

    static MouseProfile makeFactoryProfile(const QString& name = QStringLiteral("Config1"));

    // Profiles (0..4)
    size_t activeProfileIndex() const { return activeProfile_; }
    bool setActiveProfileIndex(size_t index);
    const MouseProfile& activeProfile() const { return profiles_[activeProfile_]; }
    MouseProfile& activeProfile() { return profiles_[activeProfile_]; }
    const MouseProfile& profile(size_t index) const { return profiles_[index]; }
    MouseProfile& profile(size_t index) { return profiles_[index]; }
    void resetProfile(size_t index);

    // Macros
    const std::vector<MacroDefinition>& macros() const { return macros_; }
    std::optional<MacroDefinition> findMacroById(uint32_t id) const;
    uint32_t addMacro(MacroDefinition macro);
    bool updateMacro(const MacroDefinition& macro);
    ValidationResult removeMacro(uint32_t id);
    bool isMacroInUse(uint32_t id) const;

    // Validation rules from original driver
    static ValidationResult validateProfile(const MouseProfile& profile);
    static ValidationResult validateMacro(const MacroDefinition& macro);

    void setMacros(std::vector<MacroDefinition> macros);

    bool useHoldService() const { return useHoldService_; }
    void setUseHoldService(bool enabled) { useHoldService_ = enabled; }

private:
    std::array<MouseProfile, kProfileCount> profiles_;
    size_t activeProfile_ = 0;
    std::vector<MacroDefinition> macros_;
    uint32_t nextMacroId_ = 1;
    bool useHoldService_ = true;
};

}  // namespace ms963wb
