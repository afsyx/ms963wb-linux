// SPDX-License-Identifier: AGPL-3.0-only
#include "core/Protocol.hpp"
#include "core/I18n.hpp"

#include <algorithm>

namespace ms963wb {

namespace {

constexpr uint8_t kCmdBeginWrite = 0xF5;
constexpr uint8_t kCmdPolling = 0x01;
constexpr uint8_t kCmdActiveDpiStage = 0x02;
constexpr uint8_t kCmdLod = 0x02;
constexpr uint8_t kCmdLed = 0x03;
constexpr uint8_t kCmdDpi = 0x04;
constexpr uint8_t kCmdKeyMap = 0x05;
constexpr uint8_t kCmdFireSpeed = 0x06;
constexpr uint8_t kCmdMacro = 0x07;
constexpr uint8_t kCmdCommit = 0xFA;

constexpr size_t kChunkSize = 32;
constexpr uint32_t kFireCode = 0x0218F00A;

std::vector<uint8_t> makeFeature(uint8_t cmd, uint8_t b2 = 0, uint8_t b3 = 0, uint8_t b4 = 0,
                                 uint8_t b5 = 0, uint8_t b6 = 0, uint8_t b7 = 0) {
    return {kReportId, cmd, b2, b3, b4, b5, b6, b7};
}

uint32_t modCode(uint8_t mods, uint8_t hid) {
    return (static_cast<uint32_t>(hid) << 16) | (static_cast<uint32_t>(mods) << 8);
}

uint32_t consumerCode(uint16_t usage) {
    return (static_cast<uint32_t>(usage) << 16) | 0x03;
}

// --- Makro kodlayıcı (ortak iç gerçekleme) ---
struct MacroEncodeResult {
    std::array<uint8_t, kMacroBufferSize> buf{};
    size_t records = 0;
    bool truncated = false;
};

void putDelay(uint8_t* rec, uint32_t ms) {
    // rec: açık tuş kaydı; flags alanına aralık bitleri eklenir.
    if (ms > 6553500) ms = 6553500;
    uint32_t val;
    if (ms <= 1270) {
        rec[0] |= 0x01;
        val = ms / 5;
        rec[2] = val & 0xFF;
        rec[3] = (val >> 8) & 0xFF;
    } else if (ms <= 1310700) {
        rec[0] |= 0x02;
        val = ms / 20;
        rec[2] = val & 0xFF;
        rec[3] = (val >> 8) & 0xFF;
    } else if (ms <= 3276750) {
        rec[0] |= 0x05;
        val = ms / 50;
        rec[2] = (val >> 8) & 0xFF;  // bu aralıkta yüksek bayt önce
        rec[3] = val & 0xFF;
    } else {
        rec[0] |= 0x0A;
        val = ms / 100;
        rec[2] = val & 0xFF;
        rec[3] = (val >> 8) & 0xFF;
    }
}

MacroEncodeResult encodeMacroImpl(uint8_t slot, const MacroDefinition& macro) {
    MacroEncodeResult r;
    auto& b = r.buf;
    b[0] = slot;
    b[1] = static_cast<uint8_t>(macro.loopMode);
    b[2] = static_cast<uint8_t>(macro.loopCount & 0xFF);
    b[3] = static_cast<uint8_t>((macro.loopCount >> 8) & 0xFF);

    size_t idx = 0;        // bir sonraki kayıt
    bool sawEvent = false;
    bool open = false;     // son tuş kaydı henüz gecikmeyle kapatılmadı
    auto rec = [&](size_t i) { return b.data() + 4 + i * 4; };

    // Açık kaydı gecikme 0 ile kapat ve ilerle.
    auto closeOpen = [&]() {
        if (open) {
            putDelay(rec(idx), 0);
            ++idx;
            open = false;
        }
    };

    for (const auto& ev : macro.events) {
        if (ev.kind == MacroEventKind::Delay) {
            if (macro.ignoreDelay) continue;
            if (open) {
                putDelay(rec(idx), ev.value);
                ++idx;
                open = false;
            } else if (!sawEvent) {
                // Makro gecikmeyle başlıyor: bağımsız 0x04 kaydı.
                if (idx >= kMaxHardwareMacroRecords) {
                    r.truncated = true;
                } else {
                    uint8_t* p = rec(idx);
                    const uint32_t v = std::min<uint32_t>(ev.value / 100, 0xFFFF);
                    p[0] = 0x04;
                    p[1] = 0x00;
                    p[2] = v & 0xFF;
                    p[3] = (v >> 8) & 0xFF;
                    ++idx;
                }
            }
            // Aksi halde (açık kayıt yok, ardışık gecikme) yok sayılır.
            sawEvent = true;
        } else {
            sawEvent = true;
            closeOpen();
            if (idx >= kMaxHardwareMacroRecords) {
                r.truncated = true;
                continue;
            }
            uint8_t* p = rec(idx);
            p[0] = (ev.kind == MacroEventKind::KeyUp) ? 0x80 : 0x00;
            p[1] = static_cast<uint8_t>(ev.value & 0xFF);
            open = true;
        }
    }
    closeOpen();
    r.records = idx;
    return r;
}

std::vector<PacketStep> buildSequence(const MouseProfile& profile,
                                      const std::vector<MacroDefinition>& macros,
                                      bool includeKeyMapAndMacros, QString* errorOut) {
    auto fail = [&](const QString& msg) {
        if (errorOut) *errorOut = msg;
        return std::vector<PacketStep>{};
    };

    // Kural: en az bir tuş Sol Tık olmalı.
    const bool hasLeft = std::any_of(profile.buttons.begin(), profile.buttons.end(),
                                     [](const ButtonBinding& bb) {
                                         return bb.funcId == ButtonFuncId::LeftClick;
                                     });
    if (!hasLeft) return fail(TR(u"En az bir tuş 'Sol Tık' olarak yapılandırılmalıdır."));
    if (static_cast<uint8_t>(profile.ledMode) > 5) return fail(TR(u"Geçersiz LED modu."));
    if (profile.lod > 3) return fail(TR(u"LOD değeri 0..3 aralığında olmalıdır."));

    // Makro kimliklerini ardışık donanım slotlarına ata (UI tuş sırasıyla).
    std::map<uint32_t, uint8_t> slotMap;
    std::vector<const MacroDefinition*> ordered;
    for (size_t bi = 0; bi < profile.buttons.size(); ++bi) {
        const auto& bb = profile.buttons[bi];
        if (bb.funcId != ButtonFuncId::Macro) continue;
        if (slotMap.count(bb.macroId)) continue;
        const MacroDefinition* found = nullptr;
        for (const auto& m : macros) {
            if (m.id == bb.macroId) {
                found = &m;
                break;
            }
        }
        if (!found) {
            return fail(TR(u"Tuş %1 için atanan makro bulunamadı (id=%2)")
                            .arg(bi + 1)
                            .arg(bb.macroId));
        }
        slotMap[bb.macroId] = static_cast<uint8_t>(ordered.size());
        ordered.push_back(found);
    }

    std::vector<PacketStep> seq;
    auto addFeature = [&](std::vector<uint8_t> p, const QString& d) {
        seq.push_back({PacketStep::Type::SetFeature, std::move(p), d});
    };

    addFeature(Protocol::makeBeginWritePacket(), QStringLiteral("Yazma oturumunu başlat (0xF5)"));

    if (includeKeyMapAndMacros) {
        for (size_t s = 0; s < ordered.size(); ++s) {
            const MacroDefinition& m = *ordered[s];
            const auto res = encodeMacroImpl(static_cast<uint8_t>(s), m);
            if (res.truncated) {
                return fail(TR(u"Makro \"%1\" donanım sınırını (%2 kayıt) aşıyor.")
                                .arg(m.name)
                                .arg(kMaxHardwareMacroRecords));
            }
            for (size_t i = 0; i < kMacroBufferSize / kChunkSize; ++i) {
                addFeature(makeFeature(kCmdMacro, 0x09, static_cast<uint8_t>(i), 0x20,
                                       static_cast<uint8_t>(s)),
                           QStringLiteral("Makro %1 parça %2 başlığı (0x07)").arg(s).arg(i));
                std::vector<uint8_t> out;
                out.reserve(kOutputReportSize);
                out.push_back(kReportId);
                out.insert(out.end(), res.buf.begin() + i * kChunkSize,
                           res.buf.begin() + (i + 1) * kChunkSize);
                seq.push_back({PacketStep::Type::SetOutput, std::move(out),
                               QStringLiteral("Makro %1 parça %2 verisi").arg(s).arg(i)});
            }
        }

        const auto km = Protocol::encodeKeyMap(profile, slotMap);
        for (size_t i = 0; i < kKeyMapSize / kChunkSize; ++i) {
            addFeature(makeFeature(kCmdKeyMap, 0x02, static_cast<uint8_t>(i), 0x20),
                       QStringLiteral("Tuş haritası parça %1 başlığı (0x05)").arg(i));
            std::vector<uint8_t> out;
            out.reserve(kOutputReportSize);
            out.push_back(kReportId);
            out.insert(out.end(), km.begin() + i * kChunkSize, km.begin() + (i + 1) * kChunkSize);
            seq.push_back({PacketStep::Type::SetOutput, std::move(out),
                           QStringLiteral("Tuş haritası parça %1 verisi").arg(i)});
        }
    }

    addFeature(Protocol::makeLedPacket(profile.ledMode), QStringLiteral("LED efekti (0x03)"));
    // Cihazda ham 0 "kapalı kademe" değil, çok düşük bir DPI üretir (cihazda gözlendi). Kapalı kademeler
    // bu yüzden yazılmaz: yerlerine en yakın açık kademenin değeri konur (hepsi kapalıysa varsayılan).
    addFeature(Protocol::makeDpiPacket(Protocol::deviceDpiTable(profile.dpiValues)),
               QStringLiteral("DPI kademeleri (0x04)"));
    addFeature(Protocol::makePollingRatePacket(profile.pollingRate),
               QStringLiteral("Polling rate (0x01)"));
    addFeature(Protocol::makeFireSpeedPacket(profile.fireSpeedMs),
               QStringLiteral("Fire speed (0x06)"));
    addFeature(Protocol::makeActiveDpiStagePacket(profile.activeDpiStage),
               QStringLiteral("Aktif DPI kademesi (0x02)"));
    addFeature(Protocol::makeCommitPacket(), QStringLiteral("Flash'a kaydet (0xFA)"));
    return seq;
}

// Adımdan sonra beklenecek süre (ms). Tuş haritası/makro ayrı bölümlerinin son parçasından
// sonra ek 50 ms daha beklenir (bölüm sonu beklemesi).
uint32_t waitAfterMs(const std::vector<PacketStep>& seq, size_t i) {
    const PacketStep& s = seq[i];
    if (s.type == PacketStep::Type::SetOutput) {
        uint32_t w = 50;
        if (i > 0) {
            const auto& hdr = seq[i - 1].payload;
            // hdr = [07, cmd, total, idx, len, ...]; son parça ise bölüm sonu beklemesi ekle.
            if (hdr.size() >= 4 && (hdr[1] == kCmdKeyMap || hdr[1] == kCmdMacro) &&
                hdr[3] + 1 == hdr[2]) {
                w += 50;
            }
        }
        return w;
    }
    const uint8_t cmd = s.payload.size() > 1 ? s.payload[1] : 0;
    switch (cmd) {
        case kCmdBeginWrite: return 50;
        case kCmdKeyMap:
        case kCmdMacro: return 10;
        case kCmdDpi: return 50;
        case kCmdLed:
        case kCmdLod:
        case kCmdPolling:
        case kCmdFireSpeed: return 20;
        case kCmdCommit: return 250;
        default: return 0;
    }
}

}  // namespace

uint8_t Protocol::encodeDpi(uint16_t dpi) {
    if (dpi == 0) return 0;
    const int raw = static_cast<int>(dpi / 100) - 2;
    return static_cast<uint8_t>(std::clamp(raw, 1, 255));
}

uint16_t Protocol::decodeDpi(uint8_t raw) {
    if (raw == 0) return 0;
    return static_cast<uint16_t>((static_cast<unsigned>(raw) + 2) * 100);
}

std::array<uint16_t, kDpiStageCount> Protocol::deviceDpiTable(const std::array<uint16_t, kDpiStageCount>& dpi) {
    auto out = dpi;
    uint16_t last = 0;
    for (uint16_t v : out) { if (v > 0) { last = v; break; } }
    if (last == 0) last = 800;
    for (auto& v : out) { if (v > 0) last = v; else v = last; }
    // Cihazdan geri okununca aynı değer çıksın diye kodlama yuvarlamasından geçir.
    for (auto& v : out) v = decodeDpi(encodeDpi(v));
    return out;
}

size_t Protocol::hardwareSlotForUiButton(size_t uiIndex) {
    if (uiIndex == 3) return 4;
    if (uiIndex == 4) return 3;
    return uiIndex;
}

uint32_t Protocol::encodeButtonCode(const ButtonBinding& b,
                                    const std::map<uint32_t, uint8_t>& macroIdToSlot) {
    switch (b.funcId) {
        case ButtonFuncId::LeftClick: return 0x00F00001;
        case ButtonFuncId::RightClick: return 0x00F10001;
        case ButtonFuncId::MiddleClick: return 0x00F20001;
        case ButtonFuncId::Backward: return 0x00F30001;
        case ButtonFuncId::Forward: return 0x00F40001;
        case ButtonFuncId::ScrollUp: return 0x00010004;
        case ButtonFuncId::ScrollDown: return 0x00020004;
        case ButtonFuncId::DpiUp: return 0x00010007;
        case ButtonFuncId::DpiDown: return 0x00020007;
        case ButtonFuncId::DpiCycle: return 0x00030007;
        case ButtonFuncId::Fire: return kFireCode;
        case ButtonFuncId::Disable: return b.customCode;
        case ButtonFuncId::KeyCombo: return modCode(b.comboModifiers, b.comboHidKey);
        case ButtonFuncId::Macro: {
            const auto it = macroIdToSlot.find(b.macroId);
            if (it == macroIdToSlot.end()) return 0;
            return 0x00000009u | (static_cast<uint32_t>(it->second) << 16);
        }
        case ButtonFuncId::MediaPlay: return consumerCode(0xCD);
        case ButtonFuncId::MediaStop: return consumerCode(0xB7);
        case ButtonFuncId::MediaPrev: return consumerCode(0xB6);
        case ButtonFuncId::MediaNext: return consumerCode(0xB5);
        case ButtonFuncId::VolumeUp: return consumerCode(0xE9);
        case ButtonFuncId::VolumeDown: return consumerCode(0xEA);
        case ButtonFuncId::VolumeMute: return consumerCode(0xE2);
        case ButtonFuncId::MediaPlayer: return consumerCode(0x183);
        case ButtonFuncId::Cut: return modCode(ModCtrl, 0x1B);
        case ButtonFuncId::Copy: return modCode(ModCtrl, 0x06);
        case ButtonFuncId::Paste: return modCode(ModCtrl, 0x19);
        case ButtonFuncId::Undo: return modCode(ModCtrl, 0x1D);
        case ButtonFuncId::SelectAll: return modCode(ModCtrl, 0x04);
        case ButtonFuncId::Find: return modCode(ModCtrl, 0x09);
        case ButtonFuncId::NewDoc: return modCode(ModCtrl, 0x11);
        case ButtonFuncId::Print: return modCode(ModCtrl, 0x13);
        case ButtonFuncId::Save: return modCode(ModCtrl, 0x16);
        case ButtonFuncId::CloseWindow: return modCode(ModAlt, 0x3D);
        case ButtonFuncId::LockPc: return modCode(ModWin, 0x0F);
        case ButtonFuncId::RunDialog: return modCode(ModWin, 0x15);
        case ButtonFuncId::ShowDesktop: return modCode(ModWin, 0x07);
        case ButtonFuncId::WinKey: return modCode(ModWin, 0x00);
        case ButtonFuncId::MinimizeAll: return modCode(ModWin, 0x10);
        case ButtonFuncId::AltTab: return modCode(ModAlt, 0x2B);
        case ButtonFuncId::WinSearch: return modCode(ModWin, 0x14);
        case ButtonFuncId::ZoomIn: return modCode(ModWin, 0x57);
        case ButtonFuncId::ZoomOut: return modCode(ModWin, 0x56);
    }
    return 0;
}

std::array<uint8_t, kKeyMapSize> Protocol::encodeKeyMap(
    const MouseProfile& profile, const std::map<uint32_t, uint8_t>& macroIdToSlot) {
    std::array<uint8_t, kKeyMapSize> km{};
    for (size_t ui = 0; ui < kButtonCount; ++ui) {
        const uint32_t code = encodeButtonCode(profile.buttons[ui], macroIdToSlot);
        const size_t off = hardwareSlotForUiButton(ui) * 4;
        km[off + 0] = code & 0xFF;
        km[off + 1] = (code >> 8) & 0xFF;
        km[off + 2] = (code >> 16) & 0xFF;
        km[off + 3] = (code >> 24) & 0xFF;
    }
    return km;
}

std::array<uint8_t, kMacroBufferSize> Protocol::encodeMacro(uint8_t macroSlot,
                                                            const MacroDefinition& macro,
                                                            size_t* outRecordCount) {
    const auto r = encodeMacroImpl(macroSlot, macro);
    if (outRecordCount) *outRecordCount = r.records;
    return r.buf;
}

std::optional<MacroDefinition> Protocol::decodeMacro(
    const std::array<uint8_t, kMacroBufferSize>& buf) {
    if (buf[1] > 2) return std::nullopt;
    MacroDefinition m;
    m.loopMode = static_cast<MacroLoopMode>(buf[1]);
    m.loopCount = static_cast<uint16_t>(buf[2] | (buf[3] << 8));

    for (size_t i = 0; i < kMaxHardwareMacroRecords; ++i) {
        const uint8_t* r = buf.data() + 4 + i * 4;
        if (r[0] == 0 && r[1] == 0 && r[2] == 0 && r[3] == 0) break;  // boş kayıt = son
        const uint8_t flags = r[0];
        if (flags == 0x04 && r[1] == 0) {
            const uint32_t v = r[2] | (static_cast<uint32_t>(r[3]) << 8);
            m.events.push_back({MacroEventKind::Delay, v * 100});
            continue;
        }
        m.events.push_back({(flags & 0x80) ? MacroEventKind::KeyUp : MacroEventKind::KeyDown, r[1]});
        uint32_t ms = 0;
        switch (flags & 0x0F) {
            case 0x01: ms = (r[2] | (static_cast<uint32_t>(r[3]) << 8)) * 5u; break;
            case 0x02: ms = (r[2] | (static_cast<uint32_t>(r[3]) << 8)) * 20u; break;
            case 0x05: ms = ((static_cast<uint32_t>(r[2]) << 8) | r[3]) * 50u; break;
            case 0x0A: ms = (r[2] | (static_cast<uint32_t>(r[3]) << 8)) * 100u; break;
            default: break;
        }
        m.events.push_back({MacroEventKind::Delay, ms});
    }
    return m;
}

std::vector<uint8_t> Protocol::makeBeginWritePacket() { return makeFeature(kCmdBeginWrite); }
std::vector<uint8_t> Protocol::makeCommitPacket() { return makeFeature(kCmdCommit); }

std::vector<uint8_t> Protocol::makePollingRatePacket(PollingRate rate) {
    uint8_t code = static_cast<uint8_t>(rate);
    if (code != 1 && code != 2 && code != 4 && code != 8) code = 0x02;  // 500 Hz
    return makeFeature(kCmdPolling, code);
}

std::vector<uint8_t> Protocol::makeLodPacket(uint8_t lod) {
    lod = std::min<uint8_t>(lod, 3);
    return makeFeature(kCmdLod, lod, lod);
}

std::vector<uint8_t> Protocol::makeActiveDpiStagePacket(uint8_t stage) {
    stage = std::min<uint8_t>(stage, static_cast<uint8_t>(kDpiStageCount - 1));
    return makeFeature(kCmdActiveDpiStage, stage, stage);
}

std::vector<uint8_t> Protocol::makeLedPacket(LedMode mode) {
    uint8_t code = static_cast<uint8_t>(mode);
    if (code > 5) code = 0;  // Neon
    return makeFeature(kCmdLed, code);
}

std::vector<uint8_t> Protocol::makeDpiPacket(const std::array<uint16_t, kDpiStageCount>& dpi) {
    return makeFeature(kCmdDpi, encodeDpi(dpi[0]), encodeDpi(dpi[1]), encodeDpi(dpi[2]),
                       encodeDpi(dpi[3]), encodeDpi(dpi[4]), encodeDpi(dpi[5]));
}

std::vector<uint8_t> Protocol::makeFireSpeedPacket(uint16_t fireSpeedMs) {
    const uint16_t raw = std::min<uint16_t>(fireSpeedMs / 10, 300);
    return makeFeature(kCmdFireSpeed, raw & 0xFF, raw >> 8);
}

std::vector<uint8_t> Protocol::makeGetCommandPacket(uint8_t getCmd) { return makeFeature(getCmd); }

std::vector<PacketStep> Protocol::buildApplySequence(const MouseProfile& profile,
                                                     const std::vector<MacroDefinition>& macros,
                                                     QString* errorOut) {
    return buildSequence(profile, macros, true, errorOut);
}

bool Protocol::applyProfile(HidTransport& transport, const MouseProfile& profile,
                            const std::vector<MacroDefinition>& macros, QString* errorOut,
                            bool includeKeyMapAndMacros) {
    QString buildErr;
    const auto seq = buildSequence(profile, macros, includeKeyMapAndMacros, &buildErr);
    if (seq.empty()) {
        if (errorOut) *errorOut = buildErr.isEmpty() ? TR(u"Paket dizisi oluşturulamadı.")
                                                     : buildErr;
        return false;
    }
    for (size_t i = 0; i < seq.size(); ++i) {
        const PacketStep& s = seq[i];
        const bool ok = (s.type == PacketStep::Type::SetFeature) ? transport.sendFeatureReport(s.payload)
                                                                 : transport.sendOutputReport(s.payload);
        if (!ok) {
            if (errorOut) {
                *errorOut = TR(u"Adım %1/%2 gönderilemedi (%3): %4")
                                .arg(i + 1)
                                .arg(seq.size())
                                .arg(s.description, transport.lastError());
            }
            return false;
        }
        const uint32_t w = waitAfterMs(seq, i);
        if (w) transport.sleepMs(w);
    }
    return true;
}

bool Protocol::readDeviceStatus(HidTransport& transport, DeviceStatus& out, QString* errorOut) {
    auto query = [&](uint8_t cmd, std::vector<uint8_t>& data) -> bool {
        auto err = [&](const QString& what) {
            if (errorOut) {
                *errorOut = TR(u"Komut 0x%1 okunamadı: %2")
                                .arg(cmd, 2, 16, QLatin1Char('0'))
                                .arg(what);
            }
            return false;
        };
        if (!transport.sendFeatureReport(makeGetCommandPacket(cmd))) {
            return err(transport.lastError());
        }
        transport.sleepMs(15);
        std::vector<uint8_t> raw;
        for (int attempt = 0; attempt < 4; ++attempt) {
            if (attempt > 0) {
                transport.sleepMs(20);
            }
            raw.clear();
            if (!transport.getFeatureReport(kReportId, raw, kFeatureReportSize)) {
                return err(transport.lastError());
            }
            // Rapor kimliği başta ise (8 bayt) olduğu gibi, yoksa (7 bayt) başına eklenir.
            if (raw.size() == kFeatureReportSize - 1) {
                raw.insert(raw.begin(), kReportId);
            }
            if (raw.size() < kFeatureReportSize) return err(TR(u"yanıt çok kısa"));
            if (cmd == 0x80 || raw[1] == cmd) {
                data = std::move(raw);
                return true;
            }
        }
        return err(TR(u"beklenmeyen komut yanıtı"));
    };
    auto bad = [&](const QString& what) {
        if (errorOut) *errorOut = what;
        return false;
    };

    DeviceStatus st;
    std::vector<uint8_t> d;

    if (!query(0x80, d)) return false;
    st.firmwareVersion = static_cast<uint32_t>(d[2]) * 10 + d[3];

    if (!query(0x81, d)) return false;
    if (d[2] != 1 && d[2] != 2 && d[2] != 4 && d[2] != 8) {
        return bad(TR(u"Cihazdan geçersiz polling rate değeri okundu."));
    }
    st.pollingRate = static_cast<PollingRate>(d[2]);

    if (!query(0x82, d)) return false;
    if (d[2] >= kDpiStageCount) return bad(TR(u"Cihazdan geçersiz DPI kademesi okundu."));
    st.activeDpiStage = d[2];
    st.lod = std::min<uint8_t>(d[2], 3);

    if (!query(0x83, d)) return false;
    if (d[2] > 5) return bad(TR(u"Cihazdan geçersiz LED modu okundu."));
    st.ledMode = static_cast<LedMode>(d[2]);

    if (!query(0x84, d)) return false;
    for (size_t i = 0; i < kDpiStageCount; ++i) st.dpiValues[i] = decodeDpi(d[2 + i]);

    if (!query(0x86, d)) return false;
    const unsigned rawFire = d[2] | (static_cast<unsigned>(d[3]) << 8);
    st.fireSpeedMs = static_cast<uint16_t>(std::min(rawFire, 30u) * 10);

    out = st;
    return true;
}

QString Protocol::formatHex(const std::vector<uint8_t>& data) {
    QString s;
    s.reserve(static_cast<qsizetype>(data.size()) * 3);
    for (size_t i = 0; i < data.size(); ++i) {
        if (i) s += QLatin1Char(' ');
        s += QStringLiteral("%1").arg(data[i], 2, 16, QLatin1Char('0')).toUpper();
    }
    return s;
}

}  // namespace ms963wb
