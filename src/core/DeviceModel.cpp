// SPDX-License-Identifier: AGPL-3.0-only
#include "core/DeviceModel.hpp"
#include "core/I18n.hpp"

#include <algorithm>

namespace ms963wb {

DeviceModel::DeviceModel() {
    for (size_t i = 0; i < kProfileCount; ++i) {
        profiles_[i] = makeFactoryProfile(QStringLiteral("Config%1").arg(i + 1));
    }
}

MouseProfile DeviceModel::makeFactoryProfile(const QString& name) {
    // Fabrika varsayılan değerleri (cihaz üzerinde doğrulandı)
    MouseProfile p;
    p.name = name;
    p.buttons[0] = {ButtonFuncId::LeftClick, 0, 0, 0, 0};
    p.buttons[1] = {ButtonFuncId::RightClick, 0, 0, 0, 0};
    p.buttons[2] = {ButtonFuncId::MiddleClick, 0, 0, 0, 0};
    p.buttons[3] = {ButtonFuncId::Forward, 0, 0, 0, 0};
    p.buttons[4] = {ButtonFuncId::Backward, 0, 0, 0, 0};
    p.buttons[5] = {ButtonFuncId::DpiCycle, 0, 0, 0, 0};
    p.dpiValues = {800, 1600, 2400, 3200, 4800, 8000};
    p.activeDpiStage = 0;
    p.pollingRate = PollingRate::Hz500;
    p.lod = 2;
    p.fireSpeedMs = 40;
    p.ledMode = LedMode::Neon;
    return p;
}

bool DeviceModel::setActiveProfileIndex(size_t index) {
    if (index >= kProfileCount) {
        return false;
    }
    activeProfile_ = index;
    return true;
}

void DeviceModel::resetProfile(size_t index) {
    if (index < kProfileCount) {
        profiles_[index] = makeFactoryProfile(QStringLiteral("Config%1").arg(index + 1));
    }
}

std::optional<MacroDefinition> DeviceModel::findMacroById(uint32_t id) const {
    auto it = std::find_if(macros_.begin(), macros_.end(), [id](const MacroDefinition& m) {
        return m.id == id;
    });
    if (it == macros_.end()) {
        return std::nullopt;
    }
    return *it;
}

uint32_t DeviceModel::addMacro(MacroDefinition macro) {
    if (macro.id == 0) {
        macro.id = nextMacroId_++;
    } else if (macro.id >= nextMacroId_) {
        nextMacroId_ = macro.id + 1;
    }
    macros_.push_back(std::move(macro));
    return macros_.back().id;
}

bool DeviceModel::updateMacro(const MacroDefinition& macro) {
    for (auto& m : macros_) {
        if (m.id == macro.id) {
            m = macro;
            return true;
        }
    }
    return false;
}

bool DeviceModel::isMacroInUse(uint32_t id) const {
    for (const auto& p : profiles_) {
        for (const auto& b : p.buttons) {
            if (b.funcId == ButtonFuncId::Macro && b.macroId == id) {
                return true;
            }
        }
    }
    return false;
}

ValidationResult DeviceModel::removeMacro(uint32_t id) {
    // Matches original driver str_macro_msg8: "The macro is being applied and cannot be deleted!"
    if (isMacroInUse(id)) {
        return {false, TR(u"Bu makro bir profilde kullanıldığı için silinemez.")};
    }
    auto it = std::remove_if(macros_.begin(), macros_.end(), [id](const MacroDefinition& m) {
        return m.id == id;
    });
    if (it == macros_.end()) {
        return {false, TR(u"Makro bulunamadı (id=%1).").arg(id)};
    }
    macros_.erase(it, macros_.end());
    return {true, {}};
}

ValidationResult DeviceModel::validateProfile(const MouseProfile& profile) {
    // Matches original driver str_msg1: "At least one button must be configured as 'Left click'!"
    const bool hasLeftClick = std::any_of(
        profile.buttons.begin(), profile.buttons.end(), [](const ButtonBinding& b) {
            return b.funcId == ButtonFuncId::LeftClick;
        });
    if (!hasLeftClick) {
        return {false, TR(u"En az bir tuş 'Sol Tık' olarak yapılandırılmalıdır.")};
    }
    if (profile.lod > 3) {
        return {false, TR(u"LOD değeri 0..3 aralığında olmalıdır.")};
    }
    if (static_cast<uint8_t>(profile.ledMode) > 5) {
        return {false, TR(u"Geçersiz LED modu.")};
    }
    return {true, {}};
}

ValidationResult DeviceModel::validateMacro(const MacroDefinition& macro) {
    if (macro.name.trimmed().isEmpty()) {
        return {false, TR(u"Makro adı boş olamaz.")};
    }
    if (macro.loopCount < 1 || macro.loopCount > 0xFFFD) {
        return {false, TR(u"Döngü sayısı 1..65533 aralığında olmalıdır.")};
    }
    if (macro.events.empty()) {
        return {false, TR(u"Makro en az bir olay içermelidir.")};
    }
    return {true, {}};
}

void DeviceModel::setMacros(std::vector<MacroDefinition> macros) {
    macros_ = std::move(macros);
    uint32_t maxId = 0;
    for (const auto& m : macros_) {
        maxId = std::max(maxId, m.id);
    }
    nextMacroId_ = maxId + 1;
}

}  // namespace ms963wb
