// SPDX-License-Identifier: AGPL-3.0-only
pragma Singleton
import QtQuick
import MS963WB

// Rust tarafındaki `Window` durumunun QML'deki karşılığı; adlar aynıdır.
Item {
    id: app
    property var profiles: []
    property int profile: 0
    property bool busy: false
    property bool valid: true
    property string device_text: ""
    property string message: ""
    property bool needs_udev: false
    property string udev_command: ""
    property bool can_install: false
    property bool can_uninstall: false
    property bool language_tr: false
    property bool language_en: false
    property bool closed: false
    property var button_rows: []
    property int button_index: 0
    property string selected_button: ""
    property int category: 0
    property int basic: 0
    property int media: 0
    property int advanced: 0
    property int macro_choice: 0
    property int preset: 0
    property var basic_options: []
    property var media_options: []
    property var advanced_options: []
    property var macro_options: []
    property bool has_macros: false
    property var preset_options: []
    property string combo_text: ""
    property string validation: ""
    property var macro_rows: []
    property int macro_index: -1
    property var event_rows: []
    property int event_index: -1
    property bool has_macro: false
    property bool recording: false
    property bool ignore_delay: false
    property int loop_mode: 0
    property int loop_count: 1
    property int records: 0
    property string records_text: ""
    property string notice: ""
    property bool notice_warning: false
    property int stage: 0
    property int dpi1: 800
    property int dpi2: 1600
    property int dpi3: 2400
    property int dpi4: 3200
    property int dpi5: 4800
    property int dpi6: 8000
    property int polling: 0
    property int lod: 0
    property int fire: 40
    property int led: 0
    property var led_titles: []
    property var led_descriptions: []
    property bool hold_service: false
    property bool bounce_service: false
    property var dialog: ({ kind: "" })
    property string dialog_text: ""
    property int dialog_number: 0
    property bool combo_ctrl: false
    property bool combo_shift: false
    property bool combo_alt: false
    property bool combo_win: false
    property int combo_key: 0
    property var combo_keys: []
    property string combo_preview: ""
    property bool combo_valid: false
    property int event_kind: 0
    property int event_key: 0
    property var event_keys: []

    readonly property bool can_edit: has_macro && !recording
    readonly property bool idle: dialog.kind === ""

    /// Metnin seçili dildeki karşılığı. Kaynak dil Türkçedir.
    function t(text) { return bridge.translate(text); }
    function act(name, arg) { bridge.act(name, arg === undefined ? 0 : arg); }
    /// Kullanıcının değiştirdiği değer; `action` verilirse ardından o iş yapılır.
    function edit(name, value, action) {
        app[name] = value;
        bridge.edit(name, String(value));
        if (action)
            bridge.act(action, 0);
    }
    function start() { bridge.start(); }
    function closing() { bridge.closing(); }
    function key(event, pressed) { return bridge.key(event.key, event.modifiers, event.isAutoRepeat, pressed); }
    function mouse(event, pressed) { return bridge.mouse(event.button, pressed); }
    readonly property alias backend: bridge

    Bridge {
        id: bridge
        onChanged: (name, json) => app[name] = JSON.parse(json)
        onWake: ms => { clock.interval = ms; clock.restart(); }
    }
    Timer { id: clock; onTriggered: bridge.tick() }
}
