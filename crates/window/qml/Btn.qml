// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

Button {
    id: root
    property bool primary
    implicitHeight: Theme.height
    leftPadding: 14
    rightPadding: 14
    topPadding: 0
    bottomPadding: 0
    opacity: enabled ? 1 : 0.45
    font.pixelSize: Theme.px
    font.weight: primary ? Font.DemiBold : Font.Normal
    contentItem: Txt {
        text: root.text
        font: root.font
        color: root.primary ? Theme.accentText : Theme.text
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideRight
    }
    background: Edge {
        focused: root.visualFocus
        color: root.primary ? (root.down ? Qt.darker(Theme.accent, 1.2) : root.hovered ? Qt.lighter(Theme.accent, 1.12) : Theme.accent)
             : root.down ? Theme.controlDown : root.hovered ? Theme.controlHover : Theme.control
        border.color: focused ? (root.primary ? Theme.text : Theme.glow) : root.primary ? "transparent" : Theme.line
    }
    Behavior on opacity { NumberAnimation { duration: Theme.fast } }
}
