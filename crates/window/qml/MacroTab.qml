// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Layouts
import MS963WB

TabPage {
    /// Kayıt sürerken tıklaması kaydedilmeyen tek düğme.
    readonly property Item recordButton: record
    /// Listeden açılan iletişim kutusu kapanınca odak listeye döner.
    property Item back: null
    function ask(name, arg) {
        back = events;
        App.act(name, arg);
    }
    component Small: TopMenu { implicitWidth: 190; background: Sheet { implicitWidth: 190 } }
    Small {
        id: addMenu
        Entry { text: App.t("Tuş Ekle"); onTriggered: ask("event_add_key") }
        Entry { text: App.t("Gecikme Ekle"); onTriggered: ask("event_add_delay") }
    }
    Small {
        id: rowMenu
        onClosed: if (App.idle) events.forceActiveFocus()
        Entry { text: App.t("Düzenle"); onTriggered: ask("event_edit") }
        Small {
            title: App.t("Altına ekle")
            Entry { text: App.t("Tuş"); onTriggered: ask("event_add_key", App.event_index + 1) }
            Entry { text: App.t("Gecikme"); onTriggered: ask("event_add_delay", App.event_index + 1) }
        }
        Divider { }
        Entry { text: App.t("Yukarı taşı"); enabled: App.event_index > 0; onTriggered: App.act("event_move", -1) }
        Entry { text: App.t("Aşağı taşı"); enabled: App.event_index < App.event_rows.length - 1; onTriggered: App.act("event_move", 1) }
        Divider { }
        Entry { text: App.t("Sil"); onTriggered: App.act("event_remove") }
    }
    component Tool: Btn { Layout.fillWidth: true; Layout.preferredWidth: 60; leftPadding: 6; rightPadding: 6 }
    component Loop: Radio {
        property int mode
        enabled: App.can_edit
        checked: App.has_macro && App.loop_mode === mode
        onClicked: {
            App.edit("loop_mode", mode, "macro_options_edited");
            checked = Qt.binding(() => App.has_macro && App.loop_mode === mode);
        }
    }
    RowLayout {
        spacing: 11
        Layout.fillWidth: true
        Layout.fillHeight: true
        Card {
            title: App.t("Makro Listesi")
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredWidth: 186
            Layout.horizontalStretchFactor: 1
            Layout.minimumWidth: 186
            Rows {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumHeight: 90
                label: App.t("Makro Listesi")
                model: App.macro_rows
                index: App.macro_index
                enabled: !App.recording
                onPicked: i => App.edit("macro_index", i, "macro_selected")
                delegate: RowItem {
                    id: item
                    label: modelData
                    Txt {
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        text: item.modelData
                        font.weight: item.current ? Font.DemiBold : Font.Normal
                        elide: Text.ElideRight
                    }
                }
            }
            RowLayout {
                spacing: 7
                Tool { text: App.t("Yeni"); onClicked: App.act("macro_new") }
                Tool { text: App.t("Adlandır"); enabled: App.can_edit; onClicked: App.act("macro_rename") }
            }
            Tool { text: App.t("Sil"); enabled: App.can_edit; onClicked: App.act("macro_delete") }
        }
        Card {
            title: App.t("Makro Editörü")
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredWidth: 330
            Layout.horizontalStretchFactor: 3
            spacing: 8
            RowLayout {
                spacing: 7
                Tool { id: record; Layout.horizontalStretchFactor: 2; text: App.recording ? App.t("Kaydı Durdur") : App.t("Kaydı Başlat"); primary: true; enabled: App.has_macro; onClicked: App.act("record_toggled") }
                Tool {
                    id: add
                    Layout.minimumWidth: 110
                    rightPadding: 26
                    text: App.t("Ekle")
                    enabled: App.can_edit
                    readonly property bool open: addMenu.visible && addMenu.parent === add
                    down: pressed || open
                    onClicked: addMenu.popup(add, add.width - addMenu.width, add.height + 4)
                    Chevron { open: add.open; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } }
                }
            }
            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumHeight: 88
                radius: Theme.radius
                color: Theme.field
                border { width: 1; color: Theme.line }
                component Cell: Txt { anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight }
                Item {
                    id: head
                    x: 5
                    width: parent.width - 10
                    height: Theme.height * 0.85
                    Cell { x: 10; text: "#"; color: Theme.muted; font.pixelSize: Theme.small }
                    Cell { x: 48; text: App.t("Tür"); color: Theme.muted; font.pixelSize: Theme.small }
                    Cell { x: 48 + (head.width - 48) / 3; text: App.t("Tuş / Değer"); color: Theme.muted; font.pixelSize: Theme.small }
                }
                Rectangle { anchors.top: head.bottom; x: 1; width: parent.width - 2; height: 1; color: Theme.line }
                // Satırların dışında kalan boş alan.
                MouseArea {
                    id: empty
                    anchors.fill: parent
                    enabled: App.can_edit
                    acceptedButtons: Qt.RightButton
                    onPressed: event => addMenu.popup(empty, event.x, event.y)
                }
                Rows {
                    id: events
                    editable: App.can_edit
                    onOpened: ask("event_edit")
                    onRemoved: App.act("event_remove")
                    onMoved: by => App.act("event_move", by)
                    onMenu: (row, at) => (row < 0 ? addMenu : rowMenu).popup(events, at.x, at.y)
                    anchors { fill: parent; margins: 5; topMargin: head.height + 5 }
                    spacing: 1
                    label: App.t("Makro Editörü")
                    model: App.event_rows
                    index: App.event_index
                    onPicked: i => App.edit("event_index", i)
                    follow: App.recording
                    delegate: RowItem {
                        id: event
                        height: Math.round(Theme.px * 2)
                        label: modelData.join(" ")
                        Cell { x: 10; width: 36; text: event.modelData[0]; color: Theme.muted }
                        Cell { x: 48; width: (head.width - 48) / 3 - 8; text: event.modelData[1] }
                        Cell { x: 48 + (head.width - 48) / 3; width: (head.width - 48) * 2 / 3 - 44; text: event.modelData[2]; font.weight: Font.DemiBold }
                    }
                }
            }
            Check {
                Layout.fillWidth: true
                text: App.t("Olaylar arası gecikmeyi yoksay")
                enabled: App.can_edit
                checked: App.ignore_delay
                onToggled: App.edit("ignore_delay", checked, "macro_options_edited")
            }
            Txt { text: App.t("Döngü Modu"); color: Theme.muted; font { pixelSize: Theme.small; weight: Font.DemiBold } }
            Flow {
                Layout.fillWidth: true
                spacing: 8
                Accessible.role: Accessible.Grouping
                Accessible.name: App.t("Döngü Modu")
                Loop { mode: 0; text: App.t("Tuş bırakılana kadar"); height: Theme.height; rightPadding: 8 }
                Loop { mode: 1; text: App.t("Tekrar basılana kadar"); height: Theme.height; rightPadding: 8 }
                Row {
                    spacing: 9
                    Loop { mode: 2; text: App.t("Tekrar sayısı:"); height: Theme.height }
                    Spin {
                        from: 1
                        to: 65533
                        enabled: App.can_edit && App.loop_mode === 2
                        value: App.loop_count
                        label: App.t("Tekrar sayısı:")
                        onEdited: v => App.edit("loop_count", v, "macro_options_edited")
                    }
                }
            }
            RowLayout {
                spacing: 9
                Txt { text: App.records_text; wrapMode: Text.WordWrap; Layout.fillWidth: true; Layout.minimumWidth: 120; Layout.preferredWidth: 100 }
                Rectangle {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 60
                    Layout.preferredWidth: 90
                    implicitHeight: 6
                    radius: 3
                    color: Theme.control
                    Accessible.role: Accessible.ProgressBar
                    Accessible.name: App.records_text
                    Rectangle {
                        width: parent.width * Math.min(1, App.records / 71)
                        height: parent.height
                        radius: 3
                        color: App.records > 71 ? Theme.warning : Theme.glow
                        Behavior on width { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
                    }
                }
                Help { about: App.t("Uzun gecikmeli donanım makroları 2.4 GHz kablosuz modda donanım kısıtı nedeniyle kararsız olabilir; kablolu USB bağlantısında tutarlı çalışır.") }
            }
        }
    }
    Banner { visible: App.notice !== ""; text: App.notice; warning: App.notice_warning; Layout.fillWidth: true }
}
