// SPDX-License-Identifier: AGPL-3.0-only
//! Uygulama (Apply) dizisi: denetim, paket listesi ve gönderim (2.1, 7.1, 7.5).

use std::collections::BTreeMap;

use crate::button::{ButtonBinding, ButtonFunction, encode_key_map};
use crate::error::{ApplyError, BuildError};
use crate::macros::{Macro, encode_macro};
use crate::packets::{
    MAX_LED, Packet, active_stage_packet, device_dpi_table, dpi_packet, feature, fire_packet,
    led_packet, output, polling_packet,
};
use crate::transport::Transport;
use crate::{BUTTON_COUNT, DPI_STAGE_COUNT, cmd};

/// Cihaza yazılacak ayarlar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// UI sırasıyla düğme atamaları.
    pub buttons: [ButtonBinding; BUTTON_COUNT],
    /// DPI kademeleri; `0` kapalı kademe.
    pub dpi: [u16; DPI_STAGE_COUNT],
    /// Aktif kademe (`0..5`).
    pub active_stage: u8,
    /// Ham polling kodu (`1, 2, 4, 8`).
    pub polling: u8,
    /// LOD (`0..3`, yalnız denetlenir).
    pub lod: u8,
    /// Ham LED kodu (`0..5`).
    pub led: u8,
    /// Fire hızı (ms).
    pub fire_ms: u16,
}

impl Settings {
    /// Fabrika varsayılanları.
    pub fn factory() -> Self {
        use ButtonFunction as F;
        Self {
            buttons: [
                ButtonBinding::new(F::LeftClick),
                ButtonBinding::new(F::RightClick),
                ButtonBinding::new(F::MiddleClick),
                ButtonBinding::new(F::Forward),
                ButtonBinding::new(F::Backward),
                ButtonBinding::new(F::DpiCycle),
            ],
            dpi: [800, 1600, 2400, 3200, 4800, 8000],
            active_stage: 0,
            polling: 2,
            lod: 2,
            led: 0,
            fire_ms: 40,
        }
    }
}

/// Dizideki adımın türü.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    BeginWrite,
    MacroHeader { slot: u8, chunk: u8 },
    MacroData { slot: u8, chunk: u8 },
    KeyMapHeader { chunk: u8 },
    KeyMapData { chunk: u8 },
    Led,
    Dpi,
    Polling,
    Fire,
    ActiveStage,
    Commit,
}

impl StepKind {
    /// Adımın Feature komut baytı; Output veri parçalarında `None`.
    pub fn command(self) -> Option<u8> {
        match self {
            Self::BeginWrite => Some(cmd::BEGIN_WRITE),
            Self::MacroHeader { .. } => Some(cmd::MACRO_HEADER),
            Self::KeyMapHeader { .. } => Some(cmd::KEY_MAP_HEADER),
            Self::Led => Some(cmd::SET_LED),
            Self::Dpi => Some(cmd::SET_DPI),
            Self::Polling => Some(cmd::SET_POLLING),
            Self::Fire => Some(cmd::SET_FIRE),
            Self::ActiveStage => Some(cmd::SET_ACTIVE_STAGE),
            Self::Commit => Some(cmd::COMMIT),
            Self::MacroData { .. } | Self::KeyMapData { .. } => None,
        }
    }
}

/// Gönderilecek paket ve ardından beklenecek süre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub kind: StepKind,
    pub packet: Packet,
    /// Gönderimden sonra beklenecek süre (ms).
    pub wait_ms: u32,
}

const MAX_LOD: u8 = 3;
const CHUNK_SIZE: usize = 32;
/// Makro tamponunun parça sayısı (`0x07` başlığının `B2` baytı).
const MACRO_CHUNKS: u8 = 9;
/// Tuş haritasının parça sayısı (`0x05` başlığının `B2` baytı).
const KEY_MAP_CHUNKS: u8 = 2;

const WAIT_BEGIN_MS: u32 = 50;
const WAIT_HEADER_MS: u32 = 10;
const WAIT_DATA_MS: u32 = 50;
/// Bölümün son parçasından sonra: 50 + 50 ms.
const WAIT_LAST_DATA_MS: u32 = 100;
const WAIT_DPI_MS: u32 = 50;
const WAIT_SETTING_MS: u32 = 20;
const WAIT_COMMIT_MS: u32 = 250;

/// Başlık + veri adım çiftlerini ekler.
fn push_transfer(
    steps: &mut Vec<Step>,
    data: &[u8],
    header: impl Fn(u8) -> [u8; 8],
    header_kind: impl Fn(u8) -> StepKind,
    data_kind: impl Fn(u8) -> StepKind,
) {
    let count = data.len() / CHUNK_SIZE;
    for (i, chunk) in data.chunks_exact(CHUNK_SIZE).enumerate() {
        let idx = i as u8;
        steps.push(Step {
            kind: header_kind(idx),
            packet: Packet::Feature(header(idx)),
            wait_ms: WAIT_HEADER_MS,
        });
        steps.push(Step {
            kind: data_kind(idx),
            packet: Packet::Output(output(chunk)),
            wait_ms: if i + 1 == count {
                WAIT_LAST_DATA_MS
            } else {
                WAIT_DATA_MS
            },
        });
    }
}

/// Ayarları denetler ve gönderilecek adımları kurar.
pub fn build_sequence(
    settings: &Settings,
    macros: &[Macro],
    include_key_map: bool,
) -> Result<Vec<Step>, BuildError> {
    // 1. En az bir Sol Tık
    if !settings
        .buttons
        .iter()
        .any(|b| b.function == ButtonFunction::LeftClick)
    {
        return Err(BuildError::NoLeftClick);
    }
    // 2. LED
    if settings.led > MAX_LED {
        return Err(BuildError::InvalidLed);
    }
    // 3. LOD
    if settings.lod > MAX_LOD {
        return Err(BuildError::InvalidLod);
    }
    // 4. Makro slotları (UI sırasıyla, ilk rastlanan slot 0)
    let mut slots: BTreeMap<u32, u8> = BTreeMap::new();
    let mut assigned: Vec<&Macro> = Vec::new();
    for (button, binding) in settings.buttons.iter().enumerate() {
        if binding.function != ButtonFunction::Macro || slots.contains_key(&binding.macro_id) {
            continue;
        }
        let m = macros
            .iter()
            .find(|m| m.id == binding.macro_id)
            .ok_or(BuildError::MacroNotFound {
                button,
                macro_id: binding.macro_id,
            })?;
        slots.insert(binding.macro_id, assigned.len() as u8);
        assigned.push(m);
    }
    // 5. Makrolar 71 kayda sığmalı (yalnız tuş haritası yazılacaksa)
    let mut encoded = Vec::new();
    if include_key_map {
        for (slot, m) in assigned.iter().enumerate() {
            let e = encode_macro(slot as u8, m);
            if e.truncated {
                return Err(BuildError::MacroTooLong {
                    name: m.name.clone(),
                });
            }
            encoded.push(e);
        }
    }

    let mut steps = Vec::new();
    steps.push(Step {
        kind: StepKind::BeginWrite,
        packet: Packet::Feature(feature(cmd::BEGIN_WRITE, &[])),
        wait_ms: WAIT_BEGIN_MS,
    });

    if include_key_map {
        for (slot, e) in encoded.iter().enumerate() {
            let slot = slot as u8;
            push_transfer(
                &mut steps,
                &e.buffer,
                |i| feature(cmd::MACRO_HEADER, &[MACRO_CHUNKS, i, CHUNK_SIZE as u8, slot]),
                |chunk| StepKind::MacroHeader { slot, chunk },
                |chunk| StepKind::MacroData { slot, chunk },
            );
        }
        let map = encode_key_map(&settings.buttons, &slots);
        push_transfer(
            &mut steps,
            &map,
            |i| feature(cmd::KEY_MAP_HEADER, &[KEY_MAP_CHUNKS, i, CHUNK_SIZE as u8]),
            |chunk| StepKind::KeyMapHeader { chunk },
            |chunk| StepKind::KeyMapData { chunk },
        );
    }

    let simple = [
        (StepKind::Led, led_packet(settings.led), WAIT_SETTING_MS),
        (
            StepKind::Dpi,
            dpi_packet(&device_dpi_table(&settings.dpi)),
            WAIT_DPI_MS,
        ),
        (StepKind::Polling, polling_packet(settings.polling), WAIT_SETTING_MS),
        (StepKind::Fire, fire_packet(settings.fire_ms), WAIT_SETTING_MS),
        (
            StepKind::ActiveStage,
            active_stage_packet(settings.active_stage),
            WAIT_SETTING_MS,
        ),
        (StepKind::Commit, feature(cmd::COMMIT, &[]), WAIT_COMMIT_MS),
    ];
    for (kind, packet, wait_ms) in simple {
        steps.push(Step {
            kind,
            packet: Packet::Feature(packet),
            wait_ms,
        });
    }

    Ok(steps)
}

/// Diziyi kurar ve gönderir. İlk başarısız paket işlemi durdurur.
pub fn apply(
    transport: &mut dyn Transport,
    settings: &Settings,
    macros: &[Macro],
    include_key_map: bool,
) -> Result<(), ApplyError> {
    let steps = build_sequence(settings, macros, include_key_map)?;
    let total = steps.len();
    for (i, step) in steps.iter().enumerate() {
        let result = match &step.packet {
            Packet::Feature(b) => transport.send_feature(b),
            Packet::Output(b) => transport.send_output(b),
        };
        if let Err(cause) = result {
            return Err(ApplyError::Send {
                step: i + 1,
                total,
                kind: step.kind,
                cause,
            });
        }
        transport.sleep_ms(step.wait_ms);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macros::{LoopMode, MacroEvent};
    use crate::mock::{Call, MockTransport};

    fn factory_buttons() -> [ButtonBinding; 6] {
        use ButtonFunction as F;
        [
            ButtonBinding::new(F::LeftClick),
            ButtonBinding::new(F::RightClick),
            ButtonBinding::new(F::MiddleClick),
            ButtonBinding::new(F::Forward),
            ButtonBinding::new(F::Backward),
            ButtonBinding::new(F::DpiCycle),
        ]
    }

    fn settings() -> Settings {
        Settings {
            buttons: factory_buttons(),
            dpi: [800, 1600, 2400, 3200, 4800, 8000],
            active_stage: 1,
            polling: 2,
            lod: 1,
            led: 0,
            fire_ms: 40,
        }
    }

    fn macro_binding(id: u32) -> ButtonBinding {
        let mut b = ButtonBinding::new(ButtonFunction::Macro);
        b.macro_id = id;
        b
    }

    fn mac(id: u32, name: &str, events: Vec<MacroEvent>) -> Macro {
        Macro {
            id,
            name: name.to_string(),
            loop_mode: LoopMode::Times,
            loop_count: 1,
            ignore_delay: false,
            events,
        }
    }

    fn kinds(steps: &[Step]) -> Vec<StepKind> {
        steps.iter().map(|s| s.kind).collect()
    }

    fn tail_kinds() -> Vec<StepKind> {
        vec![
            StepKind::Led,
            StepKind::Dpi,
            StepKind::Polling,
            StepKind::Fire,
            StepKind::ActiveStage,
            StepKind::Commit,
        ]
    }

    #[test]
    fn factory_settings() {
        let f = Settings::factory();
        assert_eq!(f.buttons, factory_buttons());
        assert_eq!(f.dpi, [800, 1600, 2400, 3200, 4800, 8000]);
        assert_eq!(f.active_stage, 0);
        assert_eq!(f.polling, 2);
        assert_eq!(f.lod, 2);
        assert_eq!(f.led, 0);
        assert_eq!(f.fire_ms, 40);
        // fabrika tuş haritası belgedeki 3.1 tablosuyla aynı
        let map = encode_key_map(&f.buttons, &BTreeMap::new());
        let codes: Vec<u32> = map[..24]
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        assert_eq!(
            codes,
            vec![0x00F00001, 0x00F10001, 0x00F20001, 0x00F30001, 0x00F40001, 0x00030007]
        );
    }

    #[test]
    fn factory_settings_build() {
        let steps = build_sequence(&Settings::factory(), &[], true).unwrap();
        assert_eq!(steps.len(), 11);
        assert_eq!(steps[6].packet, Packet::Feature([7, 0x04, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E]));
        assert_eq!(steps[7].packet, Packet::Feature([7, 0x01, 2, 0, 0, 0, 0, 0]));
        assert_eq!(steps[8].packet, Packet::Feature([7, 0x06, 4, 0, 0, 0, 0, 0]));
        assert_eq!(steps[9].packet, Packet::Feature([7, 0x02, 0, 0, 0, 0, 0, 0]));
    }

    #[test]
    fn step_kind_commands() {
        assert_eq!(StepKind::BeginWrite.command(), Some(0xF5));
        assert_eq!(StepKind::MacroHeader { slot: 2, chunk: 8 }.command(), Some(0x07));
        assert_eq!(StepKind::MacroData { slot: 2, chunk: 8 }.command(), None);
        assert_eq!(StepKind::KeyMapHeader { chunk: 1 }.command(), Some(0x05));
        assert_eq!(StepKind::KeyMapData { chunk: 1 }.command(), None);
        assert_eq!(StepKind::Led.command(), Some(0x03));
        assert_eq!(StepKind::Dpi.command(), Some(0x04));
        assert_eq!(StepKind::Polling.command(), Some(0x01));
        assert_eq!(StepKind::Fire.command(), Some(0x06));
        assert_eq!(StepKind::ActiveStage.command(), Some(0x02));
        assert_eq!(StepKind::Commit.command(), Some(0xFA));
    }

    #[test]
    fn step_kind_command_matches_packet() {
        let mut s = settings();
        s.buttons[3] = macro_binding(1);
        let macros = vec![mac(1, "a", vec![MacroEvent::KeyDown(4)])];
        let steps = build_sequence(&s, &macros, true).unwrap();
        for step in &steps {
            match step.packet {
                Packet::Feature(b) => assert_eq!(step.kind.command(), Some(b[1]), "{:?}", step.kind),
                Packet::Output(_) => assert_eq!(step.kind.command(), None, "{:?}", step.kind),
            }
        }
    }

    #[test]
    fn without_key_map() {
        let steps = build_sequence(&settings(), &[], false).unwrap();
        let mut expected = vec![StepKind::BeginWrite];
        expected.extend(tail_kinds());
        assert_eq!(kinds(&steps), expected);
        let bytes: Vec<&[u8]> = steps.iter().map(|s| s.packet.bytes()).collect();
        assert_eq!(bytes[0], &[7, 0xF5, 0, 0, 0, 0, 0, 0]);
        assert_eq!(bytes[1], &[7, 0x03, 0, 0, 0, 0, 0, 0]);
        assert_eq!(bytes[2], &[7, 0x04, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E]);
        assert_eq!(bytes[3], &[7, 0x01, 2, 0, 0, 0, 0, 0]);
        assert_eq!(bytes[4], &[7, 0x06, 4, 0, 0, 0, 0, 0]);
        assert_eq!(bytes[5], &[7, 0x02, 1, 1, 0, 0, 0, 0]);
        assert_eq!(bytes[6], &[7, 0xFA, 0, 0, 0, 0, 0, 0]);
        let waits: Vec<u32> = steps.iter().map(|s| s.wait_ms).collect();
        assert_eq!(waits, vec![50, 20, 50, 20, 20, 20, 250]);
    }

    #[test]
    fn with_key_map_no_macros() {
        let steps = build_sequence(&settings(), &[], true).unwrap();
        let mut expected = vec![
            StepKind::BeginWrite,
            StepKind::KeyMapHeader { chunk: 0 },
            StepKind::KeyMapData { chunk: 0 },
            StepKind::KeyMapHeader { chunk: 1 },
            StepKind::KeyMapData { chunk: 1 },
        ];
        expected.extend(tail_kinds());
        assert_eq!(kinds(&steps), expected);
        assert_eq!(steps[1].packet, Packet::Feature([7, 0x05, 0x02, 0, 0x20, 0, 0, 0]));
        assert_eq!(steps[3].packet, Packet::Feature([7, 0x05, 0x02, 1, 0x20, 0, 0, 0]));
        let waits: Vec<u32> = steps.iter().map(|s| s.wait_ms).collect();
        assert_eq!(waits, vec![50, 10, 50, 10, 100, 20, 50, 20, 20, 20, 250]);

        let map = encode_key_map(&settings().buttons, &BTreeMap::new());
        let mut first = [0u8; 33];
        first[0] = 7;
        first[1..].copy_from_slice(&map[..32]);
        let mut second = [0u8; 33];
        second[0] = 7;
        second[1..].copy_from_slice(&map[32..]);
        assert_eq!(steps[2].packet, Packet::Output(first));
        assert_eq!(steps[4].packet, Packet::Output(second));
        assert_eq!(steps[2].packet.bytes()[1..5], [0x01, 0x00, 0xF0, 0x00]);
    }

    #[test]
    fn with_macros() {
        let mut s = settings();
        s.buttons[3] = macro_binding(20);
        s.buttons[4] = macro_binding(10);
        let macros = vec![
            mac(10, "ten", vec![MacroEvent::KeyDown(0x05)]),
            mac(20, "twenty", vec![MacroEvent::KeyDown(0x04), MacroEvent::Delay(100)]),
        ];
        let steps = build_sequence(&s, &macros, true).unwrap();
        assert_eq!(steps.len(), 1 + 2 * 18 + 4 + 6);

        // UI 3 ilk rastlanan: makro 20 -> slot 0
        assert_eq!(steps[1].kind, StepKind::MacroHeader { slot: 0, chunk: 0 });
        assert_eq!(steps[1].packet, Packet::Feature([7, 0x07, 0x09, 0, 0x20, 0, 0, 0]));
        assert_eq!(steps[2].kind, StepKind::MacroData { slot: 0, chunk: 0 });
        let data = steps[2].packet.bytes();
        assert_eq!(data[0], 7);
        assert_eq!(&data[1..9], &[0, 2, 1, 0, 0x01, 0x04, 20, 0]);

        assert_eq!(steps[17].kind, StepKind::MacroHeader { slot: 0, chunk: 8 });
        assert_eq!(steps[17].packet, Packet::Feature([7, 0x07, 0x09, 8, 0x20, 0, 0, 0]));
        assert_eq!(steps[18].wait_ms, 100);
        assert_eq!(steps[16].wait_ms, 50);

        assert_eq!(steps[19].kind, StepKind::MacroHeader { slot: 1, chunk: 0 });
        assert_eq!(steps[19].packet, Packet::Feature([7, 0x07, 0x09, 0, 0x20, 1, 0, 0]));
        assert_eq!(&steps[20].packet.bytes()[1..9], &[1, 2, 1, 0, 0x01, 0x05, 0, 0]);
        assert_eq!(steps[36].wait_ms, 100);

        assert_eq!(steps[37].kind, StepKind::KeyMapHeader { chunk: 0 });
        let map = steps[38].packet.bytes();
        // UI 3 -> donanım slotu 4 (ofset 0x10), makro slot 0
        assert_eq!(&map[1 + 0x10..1 + 0x14], &[0x09, 0, 0x00, 0]);
        // UI 4 -> donanım slotu 3 (ofset 0x0C), makro slot 1
        assert_eq!(&map[1 + 0x0C..1 + 0x10], &[0x09, 0, 0x01, 0]);
    }

    #[test]
    fn shared_macro_uses_one_slot() {
        let mut s = settings();
        s.buttons[1] = macro_binding(5);
        s.buttons[2] = macro_binding(5);
        let macros = vec![mac(5, "a", vec![MacroEvent::KeyDown(4)])];
        let steps = build_sequence(&s, &macros, true).unwrap();
        assert_eq!(steps.len(), 1 + 18 + 4 + 6);
        let map = steps[20].packet.bytes();
        assert_eq!(&map[1 + 4..1 + 8], &[0x09, 0, 0, 0]);
        assert_eq!(&map[1 + 8..1 + 12], &[0x09, 0, 0, 0]);
    }

    #[test]
    fn no_left_click() {
        let mut s = settings();
        s.buttons[0] = ButtonBinding::new(ButtonFunction::RightClick);
        assert_eq!(build_sequence(&s, &[], false), Err(BuildError::NoLeftClick));
        // Sol tık başka bir düğmede olabilir
        s.buttons[5] = ButtonBinding::new(ButtonFunction::LeftClick);
        assert!(build_sequence(&s, &[], false).is_ok());
    }

    #[test]
    fn invalid_led_and_lod() {
        let mut s = settings();
        s.led = 5;
        assert!(build_sequence(&s, &[], false).is_ok());
        s.led = 6;
        assert_eq!(build_sequence(&s, &[], false), Err(BuildError::InvalidLed));
        s.led = 0;
        s.lod = 3;
        assert!(build_sequence(&s, &[], false).is_ok());
        s.lod = 4;
        assert_eq!(build_sequence(&s, &[], false), Err(BuildError::InvalidLod));
    }

    #[test]
    fn validation_order() {
        let mut s = settings();
        s.buttons[0] = macro_binding(1);
        s.led = 9;
        s.lod = 9;
        assert_eq!(build_sequence(&s, &[], true), Err(BuildError::NoLeftClick));
        s.buttons[1] = ButtonBinding::new(ButtonFunction::LeftClick);
        assert_eq!(build_sequence(&s, &[], true), Err(BuildError::InvalidLed));
        s.led = 0;
        assert_eq!(build_sequence(&s, &[], true), Err(BuildError::InvalidLod));
        s.lod = 0;
        assert_eq!(
            build_sequence(&s, &[], true),
            Err(BuildError::MacroNotFound { button: 0, macro_id: 1 })
        );
    }

    #[test]
    fn macro_not_found_even_without_key_map() {
        let mut s = settings();
        s.buttons[4] = macro_binding(77);
        assert_eq!(
            build_sequence(&s, &[], false),
            Err(BuildError::MacroNotFound { button: 4, macro_id: 77 })
        );
    }

    #[test]
    fn macro_too_long_only_with_key_map() {
        let mut s = settings();
        s.buttons[2] = macro_binding(3);
        let events: Vec<MacroEvent> = (0..72).map(|_| MacroEvent::KeyDown(4)).collect();
        let macros = vec![mac(3, "long", events)];
        assert_eq!(
            build_sequence(&s, &macros, true),
            Err(BuildError::MacroTooLong { name: "long".into() })
        );
        assert_eq!(build_sequence(&s, &macros, false).unwrap().len(), 7);
    }

    #[test]
    fn unassigned_long_macro_is_ignored() {
        let events: Vec<MacroEvent> = (0..200).map(|_| MacroEvent::KeyDown(4)).collect();
        let macros = vec![mac(3, "long", events)];
        assert!(build_sequence(&settings(), &macros, true).is_ok());
    }

    #[test]
    fn values_are_sanitized() {
        let mut s = settings();
        s.polling = 3;
        s.active_stage = 9;
        s.fire_ms = 9999;
        s.dpi = [0, 1600, 0, 0, 100, 0];
        let steps = build_sequence(&s, &[], false).unwrap();
        assert_eq!(steps[2].packet, Packet::Feature([7, 0x04, 0x0E, 0x0E, 0x0E, 0x0E, 1, 1]));
        assert_eq!(steps[3].packet, Packet::Feature([7, 0x01, 2, 0, 0, 0, 0, 0]));
        assert_eq!(steps[4].packet, Packet::Feature([7, 0x06, 0x2C, 0x01, 0, 0, 0, 0]));
        assert_eq!(steps[5].packet, Packet::Feature([7, 0x02, 5, 5, 0, 0, 0, 0]));
    }

    #[test]
    fn apply_sends_and_waits() {
        let mut t = MockTransport::new();
        apply(&mut t, &settings(), &[], true).unwrap();
        let steps = build_sequence(&settings(), &[], true).unwrap();
        let mut expected = Vec::new();
        for s in &steps {
            expected.push(match s.packet {
                Packet::Feature(b) => Call::SendFeature(b.to_vec()),
                Packet::Output(b) => Call::SendOutput(b.to_vec()),
            });
            expected.push(Call::Sleep(s.wait_ms));
        }
        assert_eq!(t.calls, expected);
        assert_eq!(t.sleeps().iter().sum::<u32>(), 50 + 10 + 50 + 10 + 100 + 20 + 50 + 60 + 250);
    }

    #[test]
    fn apply_build_error_sends_nothing() {
        let mut s = settings();
        s.led = 6;
        let mut t = MockTransport::new();
        assert_eq!(
            apply(&mut t, &s, &[], false),
            Err(ApplyError::Build(BuildError::InvalidLed))
        );
        assert!(t.calls.is_empty());
    }

    #[test]
    fn apply_stops_at_first_failure() {
        let mut t = MockTransport::new();
        t.fail_send = Some((3, "pipe".to_string()));
        assert_eq!(
            apply(&mut t, &settings(), &[], false),
            Err(ApplyError::Send {
                step: 3,
                total: 7,
                kind: StepKind::Dpi,
                cause: "pipe".to_string()
            })
        );
        assert_eq!(t.sends().len(), 3);
        assert_eq!(t.sleeps(), vec![50, 20]);
        assert!(matches!(t.calls.last(), Some(Call::SendFeature(_))));
    }

    #[test]
    fn apply_output_failure_reports_kind() {
        let mut t = MockTransport::new();
        t.fail_send = Some((5, "stall".to_string()));
        assert_eq!(
            apply(&mut t, &settings(), &[], true),
            Err(ApplyError::Send {
                step: 5,
                total: 11,
                kind: StepKind::KeyMapData { chunk: 1 },
                cause: "stall".to_string()
            })
        );
        assert!(matches!(t.calls.last(), Some(Call::SendOutput(_))));
    }

    #[test]
    fn apply_first_packet_failure() {
        let mut t = MockTransport::new();
        t.fail_send = Some((1, "gone".to_string()));
        let err = apply(&mut t, &settings(), &[], false).unwrap_err();
        assert_eq!(
            err,
            ApplyError::Send {
                step: 1,
                total: 7,
                kind: StepKind::BeginWrite,
                cause: "gone".to_string()
            }
        );
        assert!(t.sleeps().is_empty());
    }
}
