// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import MS963WB

Rectangle {
    property alias text: label.text
    property alias font: label.font
    property alias align: label.horizontalAlignment
    implicitHeight: Math.max(Theme.height, label.implicitHeight + 18)
    implicitWidth: 100
    radius: Theme.radius
    color: Theme.field
    border { width: 1; color: Theme.line }
    Txt {
        id: label
        anchors { fill: parent; leftMargin: 13; rightMargin: 13 }
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.WordWrap
    }
}
