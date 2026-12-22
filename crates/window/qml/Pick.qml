// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

// Açılır liste. `index` dışarıdaki değerdir; kullanıcı seçince `picked` gelir.
ComboBox {
    id: root
    property int index
    property string label
    signal picked(int i)

    property string typed
    property double typedAt: 0

    Accessible.name: label
    implicitHeight: Theme.height
    implicitWidth: 180
    opacity: enabled ? 1 : 0.45
    font.pixelSize: Theme.px
    leftPadding: 12
    rightPadding: 30

    // Liste yenilenince ComboBox ilk öğeye döner; dışarıdaki değer geri konur.
    function sync() {
        if (currentIndex !== index)
            currentIndex = index;
    }
    onIndexChanged: sync()
    onModelChanged: sync()
    Component.onCompleted: sync()
    onActivated: i => picked(i)

    // Harfle arama: aynı harf yinelenince sıradaki eşleşme, art arda farklı harfler gelince daralan arama.
    function find(text) {
        const now = Date.now(), fresh = now - typedAt > 400;
        if (!text || /[\u0000-\u001f\u007f\ue000-\uf8ff]/.test(text) || (text === " " && fresh))
            return -1;
        typed = (fresh ? "" : typed) + text.toLocaleLowerCase();
        typedAt = now;
        const same = [...typed].every(c => c === typed[0]), needle = same ? typed[0] : typed;
        const n = model.length, start = Math.max(currentIndex, 0) + (same ? 1 : 0);
        for (let i = 0; i < n; i++) {
            const k = (start + i) % n;
            if (String(model[k]).toLocaleLowerCase().startsWith(needle))
                return k;
        }
        return -1;
    }
    Keys.onPressed: event => {
        if (popup.visible || event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) {
            event.accepted = false;
            return;
        }
        const i = find(event.text);
        event.accepted = i >= 0;
        if (i >= 0 && i !== index)
            picked(i);
    }

    contentItem: Txt {
        text: root.displayText
        elide: Text.ElideRight
    }
    indicator: Chevron {
        open: root.popup.visible
        x: root.width - width - 12
        anchors.verticalCenter: parent.verticalCenter
    }
    background: Edge {
        focused: root.visualFocus || root.popup.visible
        color: root.hovered ? Theme.controlHover : Theme.control
    }
    delegate: ItemDelegate {
        id: row
        required property var modelData
        required property int index
        width: ListView.view.width
        implicitHeight: Theme.height
        padding: 0
        leftPadding: 10
        rightPadding: 10
        highlighted: root.highlightedIndex === index
        text: modelData
        contentItem: Txt {
            text: row.text
            elide: Text.ElideRight
            font.weight: root.currentIndex === row.index ? Font.DemiBold : Font.Normal
        }
        background: Rectangle {
            radius: 7
            color: row.highlighted ? Theme.selected : "transparent"
        }
    }
    popup: Popup {
        y: root.height + 5
        width: Math.max(root.width, 200)
        height: Math.min(contentItem.implicitHeight + 10, root.Window.height - 16, 330)
        margins: 8
        padding: 5
        contentItem: ListView {
            clip: true
            implicitHeight: contentHeight
            model: root.popup.visible ? root.delegateModel : null
            currentIndex: root.highlightedIndex
            boundsBehavior: Flickable.StopAtBounds
            highlightMoveDuration: 0
            ScrollBar.vertical: Bar { }
        }
        background: Sheet { radius: 11 }
        enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.fast } }
        exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 90 } }
    }
}
