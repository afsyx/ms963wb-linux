// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Layouts
import MS963WB

// Etiket + alan satırı; yer daralınca etiket alt satıra kayar.
RowLayout {
    property alias label: name.text
    property alias labelOpacity: name.opacity
    spacing: 10
    Layout.fillWidth: true
    Txt {
        id: name
        Layout.fillWidth: true
        Layout.minimumWidth: 80
        Layout.preferredWidth: 110
        wrapMode: Text.WordWrap
    }
}
