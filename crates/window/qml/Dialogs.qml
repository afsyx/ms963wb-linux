// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import MS963WB

// Tek iletişim kutusu katmanı; içeriğini `App.dialog` belirler.
Popup {
    id: root
    readonly property bool shown: !App.idle
    /// Kapanırken içerik bir anda boşalmasın diye son içerik saklanır.
    property var spec: ({ kind: "", title: "", text: "", accept: "", reject: "", extra: "" })
    readonly property string kind: spec.kind
    signal finished()

    function present() {
        if (App.idle) {
            close();
            return;
        }
        spec = App.dialog;
        open();
        const target = { text: input, number: number, combo: grab }[kind] ?? ok;
        target.forceActiveFocus(Qt.TabFocusReason);
        if (kind === "text")
            input.selectAll();
    }
    Connections { target: App; function onDialogChanged() { root.present(); } }
    onClosed: finished()

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(parent ? parent.width - 24 : 440, 440)
    height: Math.min(implicitHeight, parent ? parent.height - 16 : implicitHeight)
    modal: true
    focus: true
    closePolicy: Popup.NoAutoClose
    padding: 20
    background: Sheet { radius: 18 }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.5) }
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 160 }
        NumberAnimation { property: "scale"; from: 0.96; to: 1; duration: 200; easing.type: Easing.OutCubic }
    }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 100 } }

    component Mod: Check {
        property string name
        focusPolicy: Qt.NoFocus
        checked: App[name]
        onToggled: App.edit(name, checked, "combo_edited")
    }

    contentItem: ColumnLayout {
        spacing: 13
        Keys.onPressed: event => {
            event.accepted = true;
            if (event.key === Qt.Key_Escape)
                App.act("dialog_rejected");
            else if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && ok.enabled && !event.isAutoRepeat)
                App.act("dialog_accepted");
            else
                event.accepted = false;
        }
        Txt {
            text: root.spec.title
            font { pixelSize: Theme.large; weight: Font.Bold }
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
        Flickable {
            visible: root.spec.text !== ""
            Layout.fillWidth: true
            Layout.fillHeight: true
            implicitHeight: body.implicitHeight
            contentHeight: body.implicitHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: Bar { }
            Txt { id: body; width: parent.width - 10; text: root.spec.text; wrapMode: Text.WordWrap; lineHeight: 1.12 }
        }
        TextField {
            id: input
            visible: root.kind === "text"
            Layout.fillWidth: true
            implicitHeight: Theme.height
            leftPadding: 12
            rightPadding: 12
            text: App.dialog_text
            font.pixelSize: Theme.px
            color: Theme.text
            selectionColor: Theme.accent
            selectedTextColor: Theme.accentText
            Accessible.name: root.spec.text
            onTextEdited: App.edit("dialog_text", text)
            background: Edge { focused: input.activeFocus }
        }
        Spin {
            id: number
            visible: root.kind === "number"
            Layout.fillWidth: true
            from: 0
            to: 6553500
            stepSize: 5
            unit: "ms"
            value: App.dialog_number
            label: root.spec.text
            onEdited: v => App.edit("dialog_number", v)
        }
        // Odak hep burada kalır; basılan her tuş yakalanır.
        Sunken {
            id: grab
            visible: root.kind === "combo"
            Layout.fillWidth: true
            implicitHeight: Theme.height * 1.7
            text: App.combo_preview
            font { pixelSize: Theme.large; weight: Font.Bold }
            border.color: Theme.glow
            Accessible.name: App.combo_preview
            Keys.onShortcutOverride: event => event.accepted = true
            Keys.onPressed: event => {
                event.accepted = true;
                if (!App.key(event, true) && event.key === Qt.Key_Escape && event.modifiers === Qt.NoModifier)
                    App.act("dialog_rejected");
            }
        }
        Flow {
            visible: root.kind === "combo"
            Layout.fillWidth: true
            spacing: 18
            Mod { name: "combo_ctrl"; text: "Ctrl" }
            Mod { name: "combo_shift"; text: "Shift" }
            Mod { name: "combo_alt"; text: "Alt" }
            Mod { name: "combo_win"; text: "Win / Super" }
        }
        FormRow {
            visible: root.kind === "combo"
            label: App.t("Tuş:")
            Pick {
                focusPolicy: Qt.NoFocus
                Layout.preferredWidth: 240
                label: App.t("Tuş:")
                model: App.combo_keys
                index: App.combo_key
                onPicked: i => App.edit("combo_key", i, "combo_edited")
            }
        }
        FormRow {
            visible: root.kind === "event"
            label: App.t("Olay Türü:")
            Pick {
                Layout.preferredWidth: 240
                label: App.t("Olay Türü:")
                model: [App.t("Bas (Down)"), App.t("Bırak (Up)")]
                index: App.event_kind
                onPicked: i => App.edit("event_kind", i)
            }
        }
        FormRow {
            visible: root.kind === "event"
            label: App.t("Tuş / Fare:")
            Pick {
                Layout.preferredWidth: 240
                label: App.t("Tuş / Fare:")
                model: App.event_keys
                index: App.event_key
                onPicked: i => App.edit("event_key", i)
            }
        }
        RowLayout {
            Layout.topMargin: 4
            spacing: 8
            readonly property int policy: root.kind === "combo" ? Qt.NoFocus : Qt.StrongFocus
            Btn { visible: text !== ""; text: root.spec.extra; focusPolicy: parent.policy; onClicked: App.act("dialog_extra") }
            Item { Layout.fillWidth: true }
            Btn { visible: text !== ""; text: root.spec.reject; focusPolicy: parent.policy; onClicked: App.act("dialog_rejected") }
            Btn { id: ok; text: root.spec.accept; primary: true; focusPolicy: parent.policy; enabled: root.kind !== "combo" || App.combo_valid; Layout.minimumWidth: 86; onClicked: App.act("dialog_accepted") }
        }
    }
}
