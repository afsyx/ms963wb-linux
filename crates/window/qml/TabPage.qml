// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import MS963WB

// Dikeyde kayan sekme sayfası; içerik kısaysa sayfayı doldurur.
Flickable {
    id: root
    default property alias body: column.data
    readonly property int gap: bar.size < 1 ? 11 : 0
    clip: true
    contentWidth: width
    contentHeight: Math.max(height, column.implicitHeight + 4)
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: Bar { id: bar }
    ColumnLayout {
        id: column
        x: 1
        y: 1
        width: root.width - 2 - root.gap
        height: root.contentHeight - 4
        spacing: 11
    }
    // Klavyeyle gezinirken odaktaki denetim görünür kalır.
    readonly property Item focused: Window.activeFocusItem
    onFocusedChanged: {
        for (let i = focused; i; i = i.parent)
            if (i === column) {
                const y = focused.mapToItem(contentItem, 0, 0).y;
                if (focused.height < height)
                    contentY = Math.max(Math.min(contentY, y - 10), Math.min(y + focused.height + 10 - height, contentHeight - height));
                break;
            }
    }
}
