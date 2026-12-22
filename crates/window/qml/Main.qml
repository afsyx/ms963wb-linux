// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import MS963WB

Window {
    id: window
    title: App.t("Havit MS963WB Kontrol Merkezi")
    width: 900
    height: 590
    minimumWidth: App.language_en ? 630 : 600
    minimumHeight: 239
    color: Theme.window
    Component.onCompleted: {
        App.start();
        visible = true;
        idle.forceActiveFocus();
    }
    onClosing: App.closing()
    Connections {
        target: App
        function onClosedChanged() { if (App.closed) window.close(); }
        function onRecordingChanged() { idle.forceActiveFocus(); }
    }

    // Odak burada başlar ve iletişim kutusu kapanınca buraya döner; Enter yanlışlıkla bir düğmeye basmaz.
    // Kayıt sürerken bütün tuşlar buraya gelir.
    Item {
        id: idle
        Keys.onShortcutOverride: event => event.accepted = App.recording
        Keys.onPressed: event => event.accepted = App.recording && (App.key(event, true) || true)
        Keys.onReleased: event => event.accepted = App.recording && (App.key(event, false) || true)
    }

    MenuBar {
        id: menus
        width: parent.width
        leftPadding: 8
        topPadding: 5
        spacing: 2
        background: null
        delegate: MenuBarItem {
            id: entry
            implicitHeight: Math.round(Theme.px * 2)
            leftPadding: 11
            rightPadding: 11
            topPadding: 0
            bottomPadding: 0
            // Alt basılı değilken "&" işaretli harfin altı çizilmez.
            contentItem: Txt { text: entry.text.replace("&", "") }
            background: Rectangle { radius: 7; color: entry.highlighted ? Theme.controlHover : "transparent" }
        }
        TopMenu {
            title: App.t("&Dosya")
            Entry { text: App.t("Profil İçe Aktar (.ini)..."); enabled: App.idle; onTriggered: App.act("import_profile") }
            Entry { text: App.t("Profil Dışa Aktar (.ini)..."); enabled: App.idle; onTriggered: App.act("export_profile") }
            Divider { }
            Entry { text: App.t("Hakkında..."); enabled: App.idle; onTriggered: App.act("about") }
            Divider { }
            Entry { text: App.t("Çıkış"); onTriggered: App.act("quit") }
        }
        TopMenu {
            title: App.t("&Ayarlar")
            TopMenu {
                title: "Dil / Language"
                component Lang: Entry {
                    property bool on
                    checkable: true
                    checked: on
                    enabled: App.idle
                    onTriggered: checked = Qt.binding(() => on)
                }
                Lang { text: "Türkçe"; on: App.language_tr; onClicked: App.act("choose_language", 0) }
                Lang { text: "English"; on: App.language_en; onClicked: App.act("choose_language", 1) }
            }
            Divider { }
            Entry { text: App.t("Sisteme ekle / güncelle"); enabled: App.can_install && App.idle; onTriggered: App.act("install") }
            Entry { text: App.t("Sistemden kaldır..."); enabled: App.can_uninstall && App.idle; onTriggered: App.act("uninstall") }
        }
    }

    ColumnLayout {
        anchors { fill: parent; topMargin: menus.height + 6; leftMargin: 14; rightMargin: 14; bottomMargin: 11 }
        spacing: 11
        RowLayout {
            spacing: 8
            Txt { text: App.t("Aktif Profil:"); color: Theme.muted }
            Pick {
                Layout.preferredWidth: 130
                label: App.t("Aktif Profil:")
                enabled: !App.busy
                model: App.profiles
                index: App.profile
                onPicked: i => App.edit("profile", i, "profile_changed")
            }
            Item { Layout.fillWidth: true }
            Btn { text: App.t("Cihazdan Oku"); enabled: !App.busy; onClicked: App.act("read_device") }
            Btn { text: App.t("Varsayılana Sıfırla"); enabled: !App.busy; onClicked: App.act("reset_profile") }
            Btn { text: App.t("Uygula"); primary: true; enabled: !App.busy && App.valid; onClicked: App.act("apply"); Layout.minimumWidth: 84 }
        }
        TabBar {
            id: tabs
            Layout.fillWidth: true
            implicitHeight: Theme.height + 8
            padding: 4
            spacing: 3
            background: Rectangle {
                radius: 13
                color: Theme.field
                border { width: 1; color: Theme.alpha(Theme.text, 0.07) }
            }
            Repeater {
                model: [App.t("Tuşlar"), App.t("Makro"), App.t("Performans"), "LED", App.t("Servisler")]
                TabButton {
                    id: tab
                    required property string modelData
                    text: modelData
                    implicitHeight: Theme.height
                    topPadding: 0
                    bottomPadding: 0
                    contentItem: Txt {
                        text: tab.text
                        color: tab.checked ? Theme.text : Theme.muted
                        font.weight: tab.checked ? Font.DemiBold : Font.Normal
                        horizontalAlignment: Text.AlignHCenter
                        elide: Text.ElideRight
                    }
                    background: Edge {
                        radius: 10
                        focused: tab.visualFocus
                        color: tab.checked ? Theme.selected : tab.hovered ? Theme.control : "transparent"
                        border.color: focused ? Theme.glow : tab.checked ? Theme.alpha(Theme.glow, 0.55) : "transparent"
                    }
                }
            }
        }
        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: tabs.currentIndex
            KeysTab { }
            MacroTab { id: macros }
            PerformanceTab { }
            LedTab { }
            ServicesTab { }
        }
        RowLayout {
            spacing: 9
            Txt {
                Layout.fillWidth: true
                Layout.minimumWidth: 100
                Layout.leftMargin: 4
                text: App.message !== "" ? App.message : App.device_text
                color: App.message !== "" ? Theme.text : Theme.muted
                elide: Text.ElideRight
                Accessible.role: Accessible.StatusBar
                Accessible.name: text
            }
            TextEdit { id: clipboard; visible: false; text: App.udev_command }
            Btn {
                visible: App.needs_udev
                text: App.t("udev Komutunu Kopyala")
                onClicked: {
                    clipboard.selectAll();
                    clipboard.copy();
                    App.act("udev_copied");
                }
            }
            Btn { text: App.t("Yenile"); onClicked: App.act("refresh_device") }
        }
    }

    // Kayıt sürerken "Kaydı Durdur" dışındaki her tıklama kaydedilir.
    MouseArea {
        anchors.fill: parent
        enabled: App.recording
        visible: enabled
        acceptedButtons: Qt.AllButtons
        onPressed: event => {
            const b = macros.recordButton;
            event.accepted = !b.contains(mapToItem(b, event.x, event.y)) && (App.mouse(event, true) || true);
        }
        onReleased: event => App.mouse(event, false)
    }

    Dialogs {
        onFinished: {
            (macros.back || idle).forceActiveFocus();
            macros.back = null;
        }
    }

    Timer {
        running: App.backend.smoke()
        interval: 150
        onTriggered: {
            App.backend.smoke_done(window.width, window.height);
            Qt.quit();
        }
    }
    Loader { source: App.backend.test_script() }
}
