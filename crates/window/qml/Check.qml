// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

CheckBox {
    id: root
    padding: 0
    spacing: 9
    implicitHeight: Math.max(Math.round(Theme.px * 1.9), contentItem.implicitHeight)
    opacity: enabled ? 1 : 0.45
    font.pixelSize: Theme.px
    indicator: Edge {
        width: Math.round(Theme.px * 1.35)
        height: width
        radius: 6
        anchors.verticalCenter: parent.verticalCenter
        focused: root.visualFocus
        color: root.checked ? Theme.accent : root.hovered ? Theme.controlHover : Theme.field
        border.color: root.checked || focused ? Theme.glow : Theme.muted
        Canvas {
            anchors.fill: parent
            property color ink: Theme.accentText
            onInkChanged: requestPaint()
            opacity: root.checked ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: Theme.fast } }
            onPaint: {
                const c = getContext("2d"), s = width;
                c.reset();
                c.strokeStyle = ink;
                c.lineWidth = s * 0.12;
                c.lineCap = c.lineJoin = "round";
                c.moveTo(s * 0.26, s * 0.52);
                c.lineTo(s * 0.44, s * 0.69);
                c.lineTo(s * 0.75, s * 0.33);
                c.stroke();
            }
        }
    }
    contentItem: Txt {
        leftPadding: root.indicator.width + root.spacing
        text: root.text
        wrapMode: Text.WordWrap
    }
}
