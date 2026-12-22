// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Layouts
import MS963WB

TabPage {
    Card {
        title: App.t("Arka plan servisleri (systemd)")
        Layout.fillWidth: true
        RowLayout {
            spacing: 9
            Check {
                Layout.fillWidth: true
                text: App.t("Klavye tuşlarında gerçek basılı tutma (havit-hold systemd servisi)")
                checked: App.hold_service
                onToggled: App.edit("hold_service", checked, "hold_toggled")
            }
            Help { about: App.t("İşaretliyken klavye atanan tuşlar basılı tutulduğunda tuş basılı kalır. Kapatılırsa atama doğrudan fareye yazılır (tek vuruş).") }
        }
        RowLayout {
            spacing: 9
            Check {
                Layout.fillWidth: true
                text: App.t("Orta tuşun kendiliğinden çift basmasını engelle (havit-bounce systemd servisi)")
                checked: App.bounce_service
                onToggled: App.edit("bounce_service", checked, "bounce_toggled")
            }
            Help { about: App.t("Yalnızca orta tuşu etkiler. Eskimiş ya da hatalı üretilmiş bir orta tuş, bırakıldıktan birkaç milisaniye sonra kendiliğinden ikinci bir basış sinyali gönderebilir; tek tıklama çift algılanır. Bu filtre bırakmayı izleyen 40 ms içindeki basışları yok sayar. Bu süre bilinçli bir tıklama için fazla kısa olduğundan yalnızca bu fiziksel tekrarı engeller, normal kullanımı etkilemez.") }
        }
    }
    Item { Layout.fillHeight: true }
}
