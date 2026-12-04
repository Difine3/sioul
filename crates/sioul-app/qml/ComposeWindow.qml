// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// A draft in a window of its own, on a computer: what is written is
// Compose.qml, which this window holds. Closing the window closes the draft
// (saved, as Compose.qml says); sent or discarded, the draft closes its
// window. A phone has no such window: its drafts cover the main window's
// pages (main.qml, `openDraft`), and this file is left out of its build
// (build.rs, `desktop_only`).

import QtQuick

SioulWindow {
    id: composeWindow

    required property var sioul
    required property string draftId
    // The window's pictures at a phone's size (main.qml's `phoneGrab`): 412 × 891, as the main window.
    property bool phoneSize: false
    // Closing: the draft already asked, or asking now.
    property bool ending: false
    // What is written, for the window's pictures and tests.
    readonly property alias writing: writing
    property alias previewing: writing.previewing

    signal finished(string id)

    function fill(recipients, title, text) {
        writing.fill(recipients, title, text)
    }
    function prefill(recipients) {
        writing.prefill(recipients)
    }
    function setSigned(on) {
        writing.setSigned(on)
    }
    function discard() {
        writing.discard()
    }
    function send() {
        writing.send()
    }
    function grab(path) {
        writing.grab(path)
    }

    width: composeWindow.phoneSize ? 412 : 760
    height: composeWindow.phoneSize ? 891 : 680
    minimumWidth: composeWindow.phoneSize ? 0 : 480
    minimumHeight: composeWindow.phoneSize ? 0 : 420
    visible: true
    title: writing.title

    onClosing: {
        composeWindow.ending = true
        writing.close()
    }

    Compose {
        id: writing

        anchors.fill: parent
        sioul: composeWindow.sioul
        theme: composeWindow.theme
        draftId: composeWindow.draftId
        onFinished: id => {
            if (!composeWindow.ending) {
                composeWindow.ending = true
                composeWindow.close()
            }
            composeWindow.finished(id)
        }
    }
}
