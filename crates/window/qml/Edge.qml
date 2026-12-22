// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import MS963WB

// Denetimlerin ortak zemini; odaktayken vurgu renginde çerçeve ve yumuşak bir hale.
Rectangle {
    id: root
    property bool focused
    radius: Theme.radius
    color: Theme.field
    border.width: 1
    border.color: focused ? Theme.glow : Theme.line
    Behavior on color { ColorAnimation { duration: Theme.fast } }
    Behavior on border.color { ColorAnimation { duration: Theme.fast } }
    Rectangle {
        anchors { fill: parent; margins: -3 }
        radius: root.radius + 3
        color: "transparent"
        border { width: 3; color: Theme.alpha(Theme.glow, 0.28) }
        opacity: root.focused ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Theme.fast } }
    }
}
