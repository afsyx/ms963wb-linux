// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Layouts
import MS963WB

TabPage {
    id: page
    component Choice: FormRow {
        id: row
        property alias model: pick.model
        property string name
        property int category
        property bool ready: true
        visible: App.category === category
        Pick {
            id: pick
            Layout.fillWidth: true
            Layout.preferredWidth: 260
            label: row.label
            enabled: row.ready
            index: App[row.name]
            onPicked: i => App.edit(row.name, i, "binding_edited")
        }
    }
    RowLayout {
        spacing: 11
        Layout.fillWidth: true
        Layout.fillHeight: true
        Card {
            title: App.t("Fiziksel Fare Tuşları (6 Tuş)")
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredWidth: 230
            Layout.horizontalStretchFactor: 4
            Layout.minimumWidth: 230
            Rows {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumHeight: 6 * (Math.round(Theme.px * 2.9) + 3)
                label: App.t("Fiziksel Fare Tuşları (6 Tuş)")
                model: App.button_rows
                index: App.button_index
                onPicked: i => App.edit("button_index", i, "button_selected")
                delegate: RowItem {
                    id: item
                    height: Math.round(Theme.px * 2.9)
                    label: modelData.join(": ")
                    Txt {
                        x: 12
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width * 0.5 - 12
                        text: item.modelData[0]
                        font.weight: item.current ? Font.DemiBold : Font.Normal
                        elide: Text.ElideRight
                    }
                    Txt {
                        anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        width: parent.width * 0.5 - 12
                        text: item.modelData[1]
                        color: Theme.muted
                        horizontalAlignment: Text.AlignRight
                        elide: Text.ElideRight
                    }
                }
            }
        }
        Card {
            title: App.t("Tuş Atama Paneli")
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredWidth: 230
            Layout.horizontalStretchFactor: 5
            Txt {
                text: App.selected_button
                font { pixelSize: Theme.large; weight: Font.Bold }
                Layout.fillWidth: true
                Layout.bottomMargin: 4
                elide: Text.ElideRight
            }
            FormRow {
                label: App.t("Kategori:")
                Pick {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 260
                    label: App.t("Kategori:")
                    model: [App.t("Temel İşlevler"), App.t("Tuş Kombinasyonu"), App.t("Multimedya"), App.t("Gelişmiş Kısayollar"), App.t("Makro"), App.t("KDE / Özel Tuşlar (F24-F13)")]
                    index: App.category
                    onPicked: i => App.edit("category", i, "binding_edited")
                }
            }
            Choice { category: 0; name: "basic"; label: App.t("İşlev:"); model: App.basic_options }
            Sunken { visible: App.category === 1; Layout.fillWidth: true; text: App.combo_text; font.weight: Font.DemiBold }
            Btn { visible: App.category === 1; Layout.fillWidth: true; text: App.t("Tuş Kombinasyonu Yakala..."); onClicked: App.act("capture_combo") }
            Choice { category: 2; name: "media"; label: App.t("Medya İşlevi:"); model: App.media_options }
            Choice { category: 3; name: "advanced"; label: App.t("Kısayol:"); model: App.advanced_options }
            Choice { category: 4; name: "macro_choice"; label: App.t("Makro Seç:"); model: App.macro_options; ready: App.has_macros }
            Choice {
                category: 5
                name: "preset"
                label: App.t("Hazır Tuş:")
                model: App.preset_options
                Help { about: App.t("Yan tuşları KDE Plasma / KWin Global Kısayollar ekranında görünür kılmak için F24/F23 (sondan başlayarak) veya yedek Ctrl+Alt+Shift kombinasyonlarını atayabilirsiniz.") }
            }
            Item { Layout.fillHeight: true }
        }
    }
    Banner { visible: App.validation !== ""; text: App.validation; Layout.fillWidth: true }
}
