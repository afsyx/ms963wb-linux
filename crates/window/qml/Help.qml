// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

// (?) düğmesi: tıklanınca açıklama balonu.
AbstractButton {
    id: root
    property string about
    implicitWidth: Math.round(Theme.px * 1.7)
    implicitHeight: implicitWidth
    Accessible.name: App.t("Açıklama")
    Accessible.description: about
    onClicked: tip.visible ? tip.close() : tip.open()
    contentItem: Txt {
        text: "?"
        color: root.hovered || tip.visible ? Theme.text : Theme.muted
        font { pixelSize: Theme.small; weight: Font.DemiBold }
        horizontalAlignment: Text.AlignHCenter
    }
    background: Edge {
        radius: width / 2
        focused: root.visualFocus
        color: root.hovered || tip.visible ? Theme.controlHover : "transparent"
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    Popup {
        id: tip
        x: root.width - width
        y: root.height + 6
        width: Math.min(340, root.Window.width - 24)
        margins: 10
        padding: 14
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
        contentItem: Txt { text: root.about; wrapMode: Text.WordWrap; lineHeight: 1.15 }
        background: Sheet { }
        enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.fast } }
        exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 90 } }
    }
}
