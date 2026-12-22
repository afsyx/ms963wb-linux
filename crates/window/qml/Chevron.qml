// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import MS963WB

// Açılır düğmelerin aşağı oku.
Canvas {
    width: 10
    height: 6
    property bool open
    property color ink: Theme.muted
    onInkChanged: requestPaint()
    onPaint: {
        const c = getContext("2d");
        c.reset();
        c.strokeStyle = ink;
        c.lineWidth = 1.6;
        c.lineCap = c.lineJoin = "round";
        c.moveTo(1, 1);
        c.lineTo(5, 5);
        c.lineTo(9, 1);
        c.stroke();
    }
    rotation: open ? 180 : 0
    Behavior on rotation { NumberAnimation { duration: Theme.fast } }
}
