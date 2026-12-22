// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls.Basic
import MS963WB

SpinBox {
    id: root
    property string label
    property string unit
    signal edited(int v)

    Accessible.name: label
    implicitHeight: Theme.height
    implicitWidth: 128
    opacity: enabled ? 1 : 0.45
    editable: true
    font.pixelSize: Theme.px
    leftPadding: height
    rightPadding: height
    topPadding: 0
    bottomPadding: 0
    onValueModified: edited(value)

    textFromValue: v => String(v)
    valueFromText: text => parseInt(text) || from
    validator: IntValidator { bottom: root.from; top: root.to }

    contentItem: TextInput {
        id: input
        text: root.displayText
        font { pixelSize: Theme.px; weight: Font.DemiBold; features: { "tnum": 1 } }
        color: Theme.text
        selectionColor: Theme.accent
        selectedTextColor: Theme.accentText
        selectByMouse: true
        horizontalAlignment: TextInput.AlignHCenter
        verticalAlignment: TextInput.AlignVCenter
        rightPadding: suffix.visible ? suffix.width + 4 : 0
        validator: root.validator
        // Aralıktaki değer yazılırken bildirilir. (`live` yarım sayıyı alt sınıra çekiyor.)
        onTextEdited: if (acceptableInput) root.edited(parseInt(text))
        inputMethodHints: Qt.ImhDigitsOnly
        Txt {
            id: suffix
            visible: root.unit !== ""
            x: (input.width - input.rightPadding + input.contentWidth) / 2 + 4
            height: parent.height
            text: root.unit
            color: Theme.muted
            font.pixelSize: Theme.small
        }
    }
    component Step: Rectangle {
        property bool on
        property bool over
        property bool down
        property string sign
        implicitWidth: Theme.height
        implicitHeight: Theme.height
        height: root.height
        radius: Theme.radius
        color: down ? Theme.controlDown : over && on ? Theme.controlHover : "transparent"
        Rectangle { anchors.centerIn: parent; width: 10; height: 1.6; radius: 1; color: Theme.text; opacity: parent.on ? 0.8 : 0.3 }
        Rectangle { visible: parent.sign === "+"; anchors.centerIn: parent; width: 1.6; height: 10; radius: 1; color: Theme.text; opacity: parent.on ? 0.8 : 0.3 }
    }
    down.indicator: Step { sign: "-"; on: root.value > root.from; over: root.down.hovered; down: root.down.pressed }
    up.indicator: Step { x: root.width - width; sign: "+"; on: root.value < root.to; over: root.up.hovered; down: root.up.pressed }
    background: Edge { focused: root.activeFocus }
}
