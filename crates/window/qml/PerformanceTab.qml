// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import MS963WB

TabPage {
    id: page
    readonly property var stages: [["Kırmızı", "#e53935"], ["Yeşil", "#43a047"], ["Mavi", "#1e88e5"], ["Pembe", "#ec407a"], ["Sarı", "#fbc02d"], ["Turkuaz", "#00acc1"]]
    readonly property var names: [App.t("Kırmızı"), App.t("Yeşil"), App.t("Mavi"), App.t("Pembe"), App.t("Sarı"), App.t("Turkuaz")]

    Card {
        title: App.t("DPI Kademeleri (300 - 12000 DPI, 100 adım)")
        Layout.fillWidth: true
        aside: Help { about: App.t("Bir kademe düğmesine tıklayınca fare anında o DPI kademesine geçer. Farede her kademenin ışık rengi sabittir; kullanmak istemediğin bir kademenin DPI değerini komşusuyla aynı yapabilirsin.") }
        GridLayout {
            columns: 2
            columnSpacing: 16
            rowSpacing: 9
            Layout.fillWidth: true
            Repeater {
                model: page.stages
                RowLayout {
                    id: stage
                    required property var modelData
                    required property int index
                    readonly property color dot: modelData[1]
                    readonly property string name: App.t("Kademe %1 (%2)").replace("%1", index + 1).replace("%2", page.names[index])
                    readonly property string prop: "dpi" + (index + 1)
                    spacing: 7
                    Layout.fillWidth: true
                    Layout.preferredWidth: 100
                    AbstractButton {
                        id: button
                        readonly property bool on: App.stage === stage.index
                        Layout.fillWidth: true
                        Layout.minimumWidth: 116
                        implicitHeight: Theme.height
                        leftPadding: 12
                        rightPadding: 8
                        text: stage.name
                        Accessible.role: Accessible.RadioButton
                        Accessible.checked: on
                        onClicked: App.act("stage_chosen", stage.index)
                        contentItem: Row {
                            spacing: 9
                            Rectangle {
                                anchors.verticalCenter: parent.verticalCenter
                                width: 11
                                height: 11
                                radius: 6
                                color: stage.dot
                                Rectangle {
                                    anchors.centerIn: parent
                                    width: 19
                                    height: 19
                                    radius: 10
                                    color: Theme.alpha(stage.dot, 0.3)
                                    visible: button.on
                                }
                            }
                            Txt {
                                width: parent.width - 20
                                height: parent.height
                                text: button.width < 165 ? (stage.index + 1) + ". " + page.names[stage.index] : stage.name
                                font.weight: button.on ? Font.Bold : Font.Normal
                                elide: Text.ElideRight
                            }
                        }
                        background: Edge {
                            focused: button.visualFocus
                            color: button.on ? Theme.mix(Theme.card, stage.dot, 0.2) : button.down ? Theme.controlDown : button.hovered ? Theme.controlHover : Theme.control
                            border.color: button.on ? stage.dot : focused ? Theme.glow : Theme.line
                        }
                    }
                    Spin {
                        Layout.fillWidth: true
                        Layout.minimumWidth: 118
                        Layout.preferredWidth: 118
                        from: 300
                        to: 12000
                        stepSize: 100
                        unit: width > 140 ? "DPI" : ""
                        value: App[stage.prop]
                        label: stage.name + " DPI"
                        onEdited: v => App.edit(stage.prop, v, "performance_edited")
                    }
                }
            }
        }
    }
    Card {
        title: App.t("Donanım Performans Ayarları")
        Layout.fillWidth: true
        FormRow {
            label: App.t("Raporlama Hızı (saniyede kaç kez konum gönderir):")
            Pick {
                Layout.preferredWidth: 230
                label: App.t("Raporlama Hızı (saniyede kaç kez konum gönderir):")
                model: ["125 Hz (8 ms)", "250 Hz (4 ms)", "500 Hz (2 ms)", "1000 Hz (1 ms)"]
                index: App.polling
                onPicked: i => App.edit("polling", i, "performance_edited")
            }
            Help { about: App.t("Farenin bilgisayara saniyede kaç kez konum bildirdiği. Yüksek: daha akıcı imleç, biraz daha fazla işlemci/pil kullanımı. Oyun için 1000 Hz, günlük kullanım için 500 Hz yeterli.") }
        }
        FormRow {
            label: App.t("Kaldırma Mesafesi (LOD) - yakında:")
            labelOpacity: 0.5
            Pick {
                Layout.preferredWidth: 230
                label: App.t("Kaldırma Mesafesi (LOD) - yakında:")
                enabled: false
                model: [App.t("Seviye 0 (En Düşük)"), App.t("Seviye 1 (Düşük)"), App.t("Seviye 2 (Orta - Varsayılan)"), App.t("Seviye 3 (Yüksek)")]
                index: App.lod
            }
            Help { about: App.t("Farenin yüzeyden ne kadar kaldırılınca imleci durdurduğu. Bu sürümde desteklenmiyor; ileride eklenecek.") }
        }
        FormRow {
            label: App.t("Ateş tuşu tıklama aralığı (yalnızca Ateş atanmış tuşta):")
            Spin {
                Layout.preferredWidth: 230
                from: 10
                to: 300
                stepSize: 10
                unit: "ms"
                value: App.fire
                label: App.t("Ateş tuşu tıklama aralığı (yalnızca Ateş atanmış tuşta):")
                onEdited: v => App.edit("fire", v, "performance_edited")
            }
            Help { about: App.t("Yalnızca \"Ateş\" (hızlı tekrar tıklama) işlevi atanmış bir tuşta geçerli: tuş basılı tutulunca tıklamalar arasındaki süre. Küçük değer = daha hızlı tıklama.") }
        }
    }
    RowLayout {
        spacing: 8
        Layout.leftMargin: 14
        Txt { text: App.t("İşaretçi hızı ve ivmelenme ayarları nerede?"); color: Theme.muted }
        Help { about: App.t("İşaretçi hızı, ivmelenme ve tekerlek satır sayısı Linux'ta masaüstü ortamı (KDE Sistem Ayarları → Fare) tarafından yönetilir.") }
    }
    Item { Layout.fillHeight: true }
}
