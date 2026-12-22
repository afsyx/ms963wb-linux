// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

RadioButton {
    id: root
    padding: 0
    spacing: 9
    implicitHeight: Math.round(Theme.px * 1.9)
    opacity: enabled ? 1 : 0.45
    font.pixelSize: Theme.px
    autoExclusive: false
    indicator: Edge {
        width: Math.round(Theme.px * 1.35)
        height: width
        radius: width / 2
        anchors.verticalCenter: parent.verticalCenter
        focused: root.visualFocus
        color: root.checked ? Theme.accent : root.hovered ? Theme.controlHover : Theme.field
        border.color: root.checked || focused ? Theme.glow : Theme.muted
        Rectangle {
            anchors.centerIn: parent
            width: Math.round(parent.width * 0.4)
            height: width
            radius: width / 2
            color: Theme.accentText
            scale: root.checked ? 1 : 0
            Behavior on scale { NumberAnimation { duration: Theme.fast; easing.type: Easing.OutCubic } }
        }
    }
    contentItem: Txt {
        leftPadding: root.indicator.width + root.spacing
        text: root.text
        elide: Text.ElideRight
    }
}
