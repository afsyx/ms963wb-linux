// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

MenuItem {
    id: root
    implicitHeight: Theme.height
    leftPadding: 32
    rightPadding: 14
    topPadding: 0
    bottomPadding: 0
    opacity: enabled ? 1 : 0.45
    contentItem: Txt { text: root.text; elide: Text.ElideRight }
    indicator: Rectangle {
        x: 13
        anchors.verticalCenter: parent.verticalCenter
        width: 8
        height: 8
        radius: 4
        color: Theme.glow
        visible: root.checkable && root.checked
    }
    arrow: Txt {
        x: root.width - width - 12
        anchors.verticalCenter: parent.verticalCenter
        text: "›"
        color: Theme.muted
        font.pixelSize: Theme.large
        visible: root.subMenu
    }
    background: Rectangle { radius: 7; color: root.highlighted ? Theme.selected : "transparent" }
}
