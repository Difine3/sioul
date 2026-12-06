// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// A caret written as text (▾ ▸ ▴ ◂, ▼ ▶ ▲ ◀), drawn from Sioul's bundled
// arrows (go-down, go-next, go-up, go-previous), never from a font: a
// system's fonts may lack these shapes, and Windows 7 drew a box where the
// mail view's caret was (a report of 5 December 2026), whatever font Sioul
// named as a fallback. `text` keeps the caret as written, which tests and
// screen readers read; it is drawn as an icon of the words' size, tinted
// with `color`. Buttons do the same by themselves (BareButton.qml,
// style/StyleButton.qml, style/StyleToolButton.qml: a caret at the start or
// the end of their words).

import QtQuick
import QtQuick.Controls.impl

Item {
    id: caret

    // The caret as written: "▾", "▸"…
    property string text: ""
    property color color: "black"
    property font font
    // Its icon by its shape: none for any other text.
    readonly property string iconName: ({ "▾": "go-down", "▼": "go-down", "▸": "go-next", "▶": "go-next", "▴": "go-up", "▲": "go-up", "◂": "go-previous", "◀": "go-previous" })[caret.text.trim()] || ""
    readonly property int side: Math.max(10, Math.round((caret.font.pixelSize > 0 ? caret.font.pixelSize : metrics.font.pixelSize > 0 ? metrics.font.pixelSize : 14) * 0.9))

    implicitWidth: caret.side
    implicitHeight: Math.ceil(metrics.height)
    Accessible.ignored: true

    FontMetrics {
        id: metrics

        font: caret.font
    }

    // At its left, as a caret written first in a line of words was.
    IconImage {
        anchors.verticalCenter: parent.verticalCenter
        width: caret.side
        height: caret.side
        name: caret.iconName
        sourceSize: Qt.size(caret.side, caret.side)
        color: caret.color
    }
}
