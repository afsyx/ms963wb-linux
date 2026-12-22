// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

Menu {
    id: root
    padding: 5
    margins: 6
    implicitWidth: 260
    background: Sheet { implicitWidth: 260 }
    delegate: Entry { }
    enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 110 } }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 80 } }
}
