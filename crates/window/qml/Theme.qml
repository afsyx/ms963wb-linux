// SPDX-License-Identifier: AGPL-3.0-only
pragma Singleton
import QtQuick

// Renkler ve yazı tipi masaüstü temasından gelir; ara tonlar onlardan türetilir.
QtObject {
    id: t
    readonly property SystemPalette sys: SystemPalette { colorGroup: SystemPalette.Active }
    // FontInfo türü Qt 6.9 ister; Text.fontInfo aynı ölçüyü 6.8'de de verir.
    readonly property Text probe: Text { font: Qt.application.font }

    readonly property color window: sys.window
    readonly property color text: sys.windowText
    readonly property color accent: sys.highlight
    readonly property color accentText: sys.highlightedText
    // Koyu temada koyu bir vurgu rengi de seçilsin diye çerçeve, seçim ve odakta açılmış tonu kullanılır.
    readonly property color glow: dark && accent.hslLightness < 0.5 ? Qt.hsla(accent.hslHue, accent.hslSaturation, 0.5, 1) : accent
    readonly property bool dark: window.hslLightness < 0.5

    readonly property color muted: mix(window, text, 0.62)
    readonly property color line: mix(window, text, dark ? 0.16 : 0.18)
    readonly property color card: dark ? mix(window, text, 0.045) : mix(window, "#ffffff", 0.6)
    readonly property color field: dark ? mix(window, "#000000", 0.22) : mix(window, "#ffffff", 0.95)
    readonly property color control: mix(window, text, dark ? 0.11 : 0.06)
    readonly property color controlHover: mix(window, text, dark ? 0.17 : 0.11)
    readonly property color controlDown: mix(window, text, dark ? 0.22 : 0.17)
    readonly property color popup: dark ? mix(window, text, 0.08) : "#ffffff"
    readonly property color selected: mix(card, glow, dark ? 0.24 : 0.16)
    readonly property color warning: dark ? "#ff8a80" : "#b3261e"
    readonly property color info: dark ? "#90caf9" : "#0d47a1"

    readonly property int px: Math.max(11, probe.fontInfo.pixelSize)
    readonly property int small: Math.round(px * 0.9)
    readonly property int large: Math.round(px * 1.2)
    readonly property int height: Math.round(px * 2.35)
    readonly property int radius: 9
    readonly property int fast: 140

    function mix(a, b, k) {
        const x = Qt.color(a), y = Qt.color(b);
        return Qt.rgba(x.r + (y.r - x.r) * k, x.g + (y.g - x.g) * k, x.b + (y.b - x.b) * k, 1);
    }
    function alpha(c, k) {
        const x = Qt.color(c);
        return Qt.rgba(x.r, x.g, x.b, k);
    }
}
