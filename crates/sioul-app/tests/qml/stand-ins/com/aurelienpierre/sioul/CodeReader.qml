// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// The QML tests' stand-in for cpp/codereader.h: what a test sets in `codes`
// is what an image or the clipboard gives, by `imageRead` at once; a frame
// is never read.
import QtQuick

QtObject {
    property var videoSink: null
    property bool active: false
    // What the next image or paste reads: [{text, format, gs1}].
    property var codes: []
    property int reads: 0
    property bool reading: false

    signal found(var codes)
    signal imageRead(var codes)

    function readImage(file) {
        reads += 1
        imageRead(codes)
    }

    function readClipboard() {
        reads += 1
        imageRead(codes)
    }

    function clipboardHasImage() {
        return codes.length > 0
    }
}
