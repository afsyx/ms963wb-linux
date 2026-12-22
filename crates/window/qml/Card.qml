// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Layouts
import MS963WB

// Başlıklı kart. `aside` başlığın sağında durur.
Rectangle {
    id: root
    property string title
    property alias aside: corner.data
    default property alias body: column.data
    property alias spacing: column.spacing
    implicitWidth: column.implicitWidth + 28
    implicitHeight: head.height + column.implicitHeight + 34
    radius: 15
    color: Theme.card
    border { width: 1; color: Theme.alpha(Theme.text, 0.09) }
    Accessible.role: Accessible.Grouping
    Accessible.name: title
    RowLayout {
        id: head
        x: 14
        y: 11
        width: parent.width - 28
        height: Math.max(implicitHeight, Theme.px * 1.6)
        Txt {
            Layout.fillWidth: true
            text: root.title
            color: Theme.muted
            font { pixelSize: Theme.small; weight: Font.DemiBold; letterSpacing: 0.3 }
            elide: Text.ElideRight
            Accessible.ignored: true
        }
        Row { id: corner }
    }
    ColumnLayout {
        id: column
        anchors { left: parent.left; right: parent.right; top: head.bottom; bottom: parent.bottom; margins: 14; topMargin: 9 }
        spacing: 9
    }
}
