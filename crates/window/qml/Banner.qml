// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import MS963WB

Rectangle {
    id: root
    property string text
    property bool warning: true
    readonly property color ink: warning ? Theme.warning : Theme.info
    implicitHeight: label.implicitHeight + 20
    implicitWidth: 100
    radius: 11
    color: Theme.mix(Theme.window, ink, 0.12)
    border { width: 1; color: Theme.alpha(ink, 0.45) }
    Txt {
        id: label
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 13 }
        text: root.text
        color: root.ink
        wrapMode: Text.WordWrap
        Accessible.role: Accessible.AlertMessage
        Accessible.name: text
    }
}
