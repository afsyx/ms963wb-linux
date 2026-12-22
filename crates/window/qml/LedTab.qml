// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Layouts
import MS963WB

TabPage {
    Card {
        title: App.t("LED Aydınlatma Efekti")
        Layout.fillWidth: true
        spacing: 4
        Repeater {
            model: App.led_titles
            Radio {
                required property int index
                required property string modelData
                text: modelData
                checked: App.led === index
                onClicked: {
                    App.act("led_chosen", index);
                    checked = Qt.binding(() => App.led === index);
                }
            }
        }
    }
    Sunken { text: App.led_descriptions[App.led] ?? ""; align: Text.AlignLeft; radius: 13; Layout.fillWidth: true }
    Item { Layout.fillHeight: true }
}
