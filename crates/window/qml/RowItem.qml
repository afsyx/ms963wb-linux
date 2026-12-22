// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import MS963WB

// Listelerin ortak satır zemini.
Rectangle {
    id: root
    required property int index
    required property var modelData
    readonly property bool current: ListView.isCurrentItem
    property string label
    readonly property ListView view: ListView.view
    width: view.width - (view.contentHeight > view.height ? 11 : 0)
    height: Theme.height
    radius: Theme.radius
    color: current ? Theme.selected : area.containsMouse ? Theme.controlHover : "transparent"
    border { width: current ? 1 : 0; color: view.activeFocus ? Theme.glow : Theme.alpha(Theme.glow, 0.45) }
    opacity: view.dragFrom === index ? 0.5 : 1
    /// Fare satırın üstünde ya da satır seçili: silme düğmesi görünür.
    readonly property bool active: view.editable && view.dragFrom < 0 && (current || area.containsMouse || cross.containsMouse)
    Behavior on color { ColorAnimation { duration: 90 } }
    Accessible.role: Accessible.ListItem
    Accessible.name: label
    Accessible.selected: current
    Accessible.onPressAction: view.choose(index)
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: root.view.editable ? Qt.LeftButton | Qt.RightButton : Qt.LeftButton
        preventStealing: root.view.editable
        property real startY
        property bool lifted
        onPressed: event => {
            root.view.forceActiveFocus(Qt.MouseFocusReason);
            startY = event.y;
            lifted = false;
            if (event.button === Qt.RightButton) {
                root.view.choose(root.index);
                root.view.menu(root.index, mapToItem(root.view, event.x, event.y));
            }
        }
        onPositionChanged: event => {
            if (!root.view.editable || !(event.buttons & Qt.LeftButton))
                return;
            if (!lifted && Math.abs(event.y - startY) > 6) {
                lifted = true;
                root.view.drag(root.index, mapToItem(root.view, 0, event.y).y);
            } else if (root.view.dragFrom >= 0) {
                root.view.drag(root.index, mapToItem(root.view, 0, event.y).y);
            }
        }
        onReleased: root.view.drop()
        onCanceled: root.view.dragFrom = -1
        onClicked: root.view.choose(root.index)
        onDoubleClicked: event => {
            if (root.view.editable && event.button === Qt.LeftButton)
                root.view.opened();
        }
    }
    Rectangle {
        visible: root.active
        anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
        width: height
        height: Math.min(parent.height - 4, 24)
        radius: 7
        color: cross.pressed ? Theme.controlDown : cross.containsMouse ? Theme.controlHover : "transparent"
        Accessible.role: Accessible.Button
        Accessible.name: App.t("Sil")
        Accessible.onPressAction: root.view.remove(root.index)
        Txt { anchors.centerIn: parent; text: "×"; color: cross.containsMouse ? Theme.text : Theme.muted; font.pixelSize: Theme.large; Accessible.ignored: true }
        MouseArea {
            id: cross
            anchors.fill: parent
            hoverEnabled: true
            onClicked: {
                root.view.forceActiveFocus(Qt.MouseFocusReason);
                root.view.remove(root.index);
            }
        }
    }
}
