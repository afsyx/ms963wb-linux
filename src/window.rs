// SPDX-License-Identifier: AGPL-3.0-only
//! Pencerenin durumu. Arayüz kütüphanesinden bağımsızdır; değişen değerler adlarıyla ve JSON olarak
//! `take_changes` üzerinden QML'e iletilir, kullanıcının değiştirdikleri `edit` ile geri gelir.
use std::cell::RefCell;
use std::fmt::Write as _;
use std::rc::Rc;

/// JSON'a yazılabilen, gerekirse arayüzden gelen metinden okunabilen değer.
pub trait Value: Clone + PartialEq {
    fn json(&self, out: &mut String);
    fn parse(_text: &str) -> Option<Self> {
        None
    }
}

impl Value for bool {
    fn json(&self, out: &mut String) {
        let _ = write!(out, "{self}");
    }
    fn parse(text: &str) -> Option<Self> {
        text.parse().ok()
    }
}

impl Value for i32 {
    fn json(&self, out: &mut String) {
        let _ = write!(out, "{self}");
    }
    fn parse(text: &str) -> Option<Self> {
        text.parse().ok()
    }
}

impl Value for String {
    fn json(&self, out: &mut String) {
        out.push('"');
        for c in self.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                // U+2028/2029 JSON'da serbesttir; denetim karakterleri kaçırılır.
                c if c < ' ' => {
                    let _ = write!(out, "\\u{:04x}", c as u32);
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }
    fn parse(text: &str) -> Option<Self> {
        Some(text.to_owned())
    }
}

impl<T: Value> Value for Vec<T> {
    fn json(&self, out: &mut String) {
        out.push('[');
        for (i, v) in self.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            v.json(out);
        }
        out.push(']');
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogKind {
    #[default]
    None,
    Message,
    Text,
    Number,
    Combo,
    Event,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogSpec {
    pub kind: DialogKind,
    pub title: String,
    pub text: String,
    /// İlk düğme; `reject` Esc ile aynıdır.
    pub accept: String,
    pub reject: String,
    pub extra: String,
}

impl Value for DialogSpec {
    fn json(&self, out: &mut String) {
        let kind = match self.kind {
            DialogKind::None => "",
            DialogKind::Message => "message",
            DialogKind::Text => "text",
            DialogKind::Number => "number",
            DialogKind::Combo => "combo",
            DialogKind::Event => "event",
        };
        let _ = write!(out, "{{\"kind\":\"{kind}\"");
        let fields = [
            ("title", &self.title),
            ("text", &self.text),
            ("accept", &self.accept),
            ("reject", &self.reject),
            ("extra", &self.extra),
        ];
        for (name, value) in fields {
            let _ = write!(out, ",\"{name}\":");
            value.json(out);
        }
        out.push('}');
    }
}

type Changes = Rc<RefCell<Vec<(&'static str, String)>>>;

/// Tek bir durum değeri; değişince değişiklik listesine eklenir.
pub struct Prop<T> {
    name: &'static str,
    value: RefCell<T>,
    changes: Changes,
}

impl<T: Value> Prop<T> {
    fn new(name: &'static str, value: T, changes: &Changes) -> Self {
        let p = Self { name, value: RefCell::new(value), changes: changes.clone() };
        p.changed();
        p
    }

    pub fn get(&self) -> T {
        self.value.borrow().clone()
    }

    pub fn set(&self, value: T) {
        if *self.value.borrow() != value {
            *self.value.borrow_mut() = value;
            self.changed();
        }
    }

    fn changed(&self) {
        let mut json = String::new();
        self.value.borrow().json(&mut json);
        let mut changes = self.changes.borrow_mut();
        changes.retain(|c| c.0 != self.name);
        changes.push((self.name, json));
    }
}

macro_rules! window_state {
    ($($(#[$doc:meta])* $name:ident: $ty:ty = $value:expr;)*) => {
        pub struct Window {
            $($(#[$doc])* pub $name: Prop<$ty>,)*
            changes: Changes,
        }

        impl Default for Window {
            fn default() -> Self {
                let changes = Changes::default();
                Self { $($name: Prop::new(stringify!($name), $value, &changes),)* changes }
            }
        }

        impl Window {
            /// Arayüzde değiştirilen değer. Bilinmeyen ad ya da uymayan değer yok sayılır.
            pub fn edit(&self, name: &str, text: &str) -> bool {
                match name {
                    $(stringify!($name) => <$ty as Value>::parse(text).map(|v| self.$name.set(v)).is_some(),)*
                    _ => false,
                }
            }
        }
    };
}

window_state! {
    profiles: Vec<String> = Vec::new();
    profile: i32 = 0;
    busy: bool = false;
    valid: bool = true;
    device_text: String = String::new();
    message: String = String::new();
    needs_udev: bool = false;
    udev_command: String = String::new();
    can_install: bool = false;
    can_uninstall: bool = false;
    language_tr: bool = false;
    language_en: bool = false;
    /// Pencere kapansın.
    closed: bool = false;

    button_rows: Vec<Vec<String>> = Vec::new();
    button_index: i32 = 0;
    selected_button: String = String::new();
    category: i32 = 0;
    basic: i32 = 0;
    media: i32 = 0;
    advanced: i32 = 0;
    macro_choice: i32 = 0;
    preset: i32 = 0;
    basic_options: Vec<String> = Vec::new();
    media_options: Vec<String> = Vec::new();
    advanced_options: Vec<String> = Vec::new();
    macro_options: Vec<String> = Vec::new();
    has_macros: bool = false;
    preset_options: Vec<String> = Vec::new();
    combo_text: String = String::new();
    validation: String = String::new();

    macro_rows: Vec<String> = Vec::new();
    macro_index: i32 = -1;
    event_rows: Vec<Vec<String>> = Vec::new();
    event_index: i32 = -1;
    has_macro: bool = false;
    recording: bool = false;
    ignore_delay: bool = false;
    loop_mode: i32 = 0;
    loop_count: i32 = 1;
    records: i32 = 0;
    records_text: String = String::new();
    notice: String = String::new();
    notice_warning: bool = false;

    stage: i32 = 0;
    dpi1: i32 = 800;
    dpi2: i32 = 1600;
    dpi3: i32 = 2400;
    dpi4: i32 = 3200;
    dpi5: i32 = 4800;
    dpi6: i32 = 8000;
    polling: i32 = 0;
    lod: i32 = 0;
    fire: i32 = 40;

    led: i32 = 0;
    led_titles: Vec<String> = Vec::new();
    led_descriptions: Vec<String> = Vec::new();
    hold_service: bool = false;
    bounce_service: bool = false;

    dialog: DialogSpec = DialogSpec::default();
    dialog_text: String = String::new();
    dialog_number: i32 = 0;
    combo_ctrl: bool = false;
    combo_shift: bool = false;
    combo_alt: bool = false;
    combo_win: bool = false;
    combo_key: i32 = 0;
    combo_keys: Vec<String> = Vec::new();
    combo_preview: String = String::new();
    combo_valid: bool = false;
    event_kind: i32 = 0;
    event_key: i32 = 0;
    event_keys: Vec<String> = Vec::new();
}

impl Window {
    pub fn dpi(&self) -> [&Prop<i32>; 6] {
        [&self.dpi1, &self.dpi2, &self.dpi3, &self.dpi4, &self.dpi5, &self.dpi6]
    }

    /// Son çağrıdan beri değişenler: (ad, JSON).
    pub fn take_changes(&self) -> Vec<(&'static str, String)> {
        std::mem::take(&mut *self.changes.borrow_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_are_json_and_unique() {
        let w = Window::default();
        assert!(w.take_changes().iter().any(|c| *c == ("macro_index", "-1".into())));
        w.message.set("a".into());
        w.message.set("a \"b\"\\\n".into());
        w.message.set("a \"b\"\\\n".into());
        assert_eq!(w.take_changes(), [("message", r#""a \"b\"\\\u000a""#.to_owned())]);
        assert!(w.edit("dpi1", "900") && w.edit("busy", "true"));
        assert!(!w.edit("dpi1", "x") && !w.edit("yok", "1") && !w.edit("profiles", "[]"));
        assert_eq!((w.dpi1.get(), w.busy.get()), (900, true));
        w.event_rows.set(vec![vec!["1".to_owned(), "ş".to_owned()], vec![]]);
        assert_eq!(w.take_changes().last().unwrap().1, r#"[["1","ş"],[]]"#);
        w.dialog.set(DialogSpec { kind: DialogKind::Text, title: "T".into(), ..Default::default() });
        assert_eq!(
            w.take_changes()[0].1,
            r#"{"kind":"text","title":"T","text":"","accept":"","reject":"","extra":""}"#
        );
    }
}
