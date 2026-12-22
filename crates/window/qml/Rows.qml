// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

// Tek seçimli liste. `index` dışarıdaki değerdir; kullanıcı seçince `picked` gelir.
ListView {
    id: root
    property int index: -1
    property string label
    /// Yeni satır eklendikçe sona kayar.
    property bool follow
    signal picked(int i)

    // Yeni model gelince ListView kendi satırını seçer; dışarıdaki değer ve kaydırma yeri korunur.
    property real keptY: 0
    function sync() {
        currentIndex = index;
        if (follow) {
            positionViewAtEnd();
            return;
        }
        contentY = Math.max(0, Math.min(keptY, contentHeight - height));
        if (index >= 0)
            positionViewAtIndex(index, ListView.Contain);
    }
    onIndexChanged: Qt.callLater(sync)
    onModelChanged: Qt.callLater(sync)
    onMovementEnded: keptY = contentY
    function choose(i) {
        if (i < 0 || i >= count)
            return;
        keptY = contentY;
        currentIndex = i;
        if (i !== index)
            picked(i);
    }

    Accessible.role: Accessible.List
    Accessible.name: label
    clip: true
    spacing: 3
    activeFocusOnTab: true
    keyNavigationEnabled: false
    boundsBehavior: Flickable.StopAtBounds
    highlightFollowsCurrentItem: false
    ScrollBar.vertical: Bar { }
    Keys.onPressed: event => {
        const alt = event.modifiers & Qt.AltModifier, i = currentIndex;
        event.accepted = true;
        if (dragFrom >= 0) {
            if (event.key === Qt.Key_Escape)
                dragFrom = -1;
        } else if (event.key === Qt.Key_Up || event.key === Qt.Key_Down) {
            const by = event.key === Qt.Key_Up ? -1 : 1;
            if (!alt)
                choose(by < 0 ? Math.max(0, i - 1) : i + 1);
            else if (editable)
                move(i, i + by);
        } else if (event.key === Qt.Key_Home || event.key === Qt.Key_End) {
            choose(event.key === Qt.Key_Home ? 0 : count - 1);
        } else if (editable && i >= 0 && (event.key === Qt.Key_Return || event.key === Qt.Key_Enter)) {
            if (!event.isAutoRepeat)
                opened();
        } else if (editable && i >= 0 && event.key === Qt.Key_Delete) {
            remove(i);
        } else if (editable && (event.key === Qt.Key_Menu || event.key === Qt.Key_F10 && event.modifiers & Qt.ShiftModifier)) {
            const row = itemAtIndex(i);
            menu(i, row ? row.mapToItem(root, 40, row.height) : Qt.point(40, 0));
        } else {
            event.accepted = false;
        }
    }

    // --- düzenlenebilir liste: aç, sil, sürükle, sağ tık ---
    /// Satırlar açılabilir, silinebilir ve taşınabilir.
    property bool editable
    /// Seçili satır düzenlensin, silinsin, `by` satır kaysın.
    signal opened()
    signal removed()
    signal moved(int by)
    /// Sağ tık menüsü; `at` listeye göredir.
    signal menu(int row, point at)

    function remove(i) {
        choose(i);
        removed();
    }
    function move(from, to) {
        if (from < 0 || to < 0 || to >= count || from === to)
            return;
        choose(from);
        moved(to - from);
    }

    /// Sürüklenen satır ve bırakılacağı aralık (0: ilk satırın üstü).
    property int dragFrom: -1
    property int dropAt: -1
    property real dragY
    readonly property int dropTo: dropAt > dragFrom ? dropAt - 1 : dropAt
    readonly property real pitch: count > 0 ? (contentHeight + spacing) / count : 1
    onDragYChanged: aim()
    function aim() {
        dropAt = Math.max(0, Math.min(count, Math.round((dragY + contentY) / pitch)));
    }
    function drag(i, y) {
        if (dragFrom < 0) {
            choose(i);
            dragFrom = i;
        }
        dragY = y;
        aim();
    }
    function drop() {
        const from = dragFrom, to = dropTo;
        dragFrom = -1;
        if (from >= 0)
            move(from, to);
    }
    onEditableChanged: dragFrom = -1
    // Kenara yaklaşınca liste kayar.
    Timer {
        running: root.dragFrom >= 0
        interval: 30
        repeat: true
        onTriggered: {
            const by = root.dragY < 14 ? -9 : root.dragY > root.height - 14 ? 9 : 0;
            root.contentY = Math.max(0, Math.min(root.contentHeight - root.height, root.contentY + by));
            root.aim();
        }
    }
    Rectangle {
        parent: root.contentItem
        visible: root.dragFrom >= 0 && root.dropTo !== root.dragFrom
        z: 2
        y: Math.max(0, root.dropAt * root.pitch - root.spacing / 2 - 1)
        width: root.width
        height: 2
        radius: 1
        color: Theme.glow
    }
}
