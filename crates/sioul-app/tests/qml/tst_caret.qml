// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// Carets written as text (▾ ▸ ▴ ◂, ▼ ▶ ▲ ◀) are drawn from Sioul's bundled
// arrows, never from a font (Caret.qml; BareButton.qml, style/StyleButton.qml,
// style/StyleToolButton.qml): Windows 7 drew a box where the mail view's
// caret was (a report of 5 December 2026). The words keep the caret as
// written; what is drawn is the arrow, tinted as the words, and the rest of
// the words. Proven also with the system's fonts hidden (no font draws a
// caret): `FONTCONFIG_FILE` naming a configuration with no font folder.
// Run by tools/qml-test.sh.

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import QtTest
import "../../qml"
import "../../qml/style"

Item {
    id: root

    width: 400
    height: 300

    Column {
        spacing: 8

        BareButton {
            id: bare

            text: "▾  More details"
        }
        StyleButton {
            id: after

            text: "Status  ▾"
        }
        StyleToolButton {
            id: lone

            text: "◂"
        }
        StyleButton {
            id: withIcon

            text: "▸  Next"
            icon.name: "document-open"
        }
        Caret {
            id: caret

            text: "▸"
            color: "black"
            font.pixelSize: 20
        }
    }

    TestCase {
        name: "Caret"
        when: windowShown

        function label(button) {
            const kids = [button.contentItem].concat(button.contentItem.children || [])
            return kids.find(k => k.icon !== undefined && k.text !== undefined)
        }

        function test_a_caret_is_drawn_from_the_bundled_arrows() {
            compare(bare.text, "▾  More details", "the words as written")
            compare(label(bare).text, "More details", "drawn: the words without the caret")
            compare(label(bare).icon.name, "go-down")
            compare(label(after).text, "Status")
            compare(label(after).icon.name, "go-down")
            verify(label(after).mirrored, "a caret after the words: the arrow after them")
            compare(label(lone).icon.name, "go-previous")
            compare(label(lone).display, AbstractButton.IconOnly, "a caret alone: the arrow alone")
            compare(label(withIcon).icon.name, "document-open", "a button with its own icon keeps it")
            compare(caret.iconName, "go-next")
            verify(caret.width >= 16 && caret.height > 0)
        }

        // What shows: the arrow's pixels, whatever fonts the system has.
        function test_the_arrow_draws() {
            waitForRendering(caret)
            const image = grabImage(caret)
            let inked = 0
            for (let x = 0; x < image.width; x++)
                for (let y = 0; y < image.height; y++)
                    if (image.pixel(x, y).a > 0.3)
                        inked++
            verify(inked > 6, "the arrow drawn: " + inked + " pixels")
        }
    }
}
