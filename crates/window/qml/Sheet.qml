// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import MS963WB

// Üstte açılan yüzey: menü, liste, balon, iletişim kutusu.
Rectangle {
    id: root
    color: Theme.popup
    radius: 11
    border { width: 1; color: Theme.line }
    Repeater {
        model: 5
        Rectangle {
            required property int index
            z: -1
            x: -index
            y: index
            width: root.width + 2 * index
            height: root.height + index
            radius: root.radius + index
            color: Qt.rgba(0, 0, 0, 0.055)
        }
    }
}
