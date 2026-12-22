// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

ScrollBar {
    id: root
    policy: size < 1 ? ScrollBar.AlwaysOn : ScrollBar.AlwaysOff
    padding: 2
    contentItem: Rectangle {
        implicitWidth: 5
        implicitHeight: 24
        radius: 3
        color: Theme.text
        opacity: root.pressed ? 0.55 : root.hovered ? 0.4 : 0.22
        Behavior on opacity { NumberAnimation { duration: Theme.fast } }
    }
}
