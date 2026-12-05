// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// "Read a code" (docs/supplies.md, "Codes"): a barcode or a QR code read once,
// in a modal card. On a phone, the camera (CodeCamera.qml, made only while the
// card is open, so that the camera is never on otherwise), with the torch and
// the zoom; asked of Android only by this press. A refused camera gets one
// calm line and "Open an image", never a push towards Android's settings.
// Everywhere, an image: opened, dropped on the card, or pasted (a screenshot
// of a supplier's page). ZXing-C++ reads it (cpp/codereader.cpp) on a thread
// of its own, a busy sign showing meanwhile; what the code fills is Rust's
// (`supplies::code_read`). The first read closes the card.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import com.aurelienpierre.sioul

SafeDialog {
    id: scan

    required property var sioul
    required property var theme
    // The camera on a phone; an image alone on a computer.
    property bool camera: Qt.platform.os === "android"
    // What went wrong, said in one line ("No code found in this image.").
    property string problem: ""
    // The camera refused by Android: one calm line, and "Open an image".
    property bool refused: false

    // The codes read: [{text, format, gs1}].
    signal read(var codes)

    function begin() {
        scan.problem = ""
        scan.refused = false
        scan.open()
    }

    // Codes found: given once, and the card closes.
    function found(codes) {
        if (!scan.opened || codes.length === 0)
            return
        scan.read(codes)
        scan.close()
    }

    // An image's codes; none found said in one line.
    function fromImage(codes) {
        if (codes.length === 0) {
            scan.problem = scan.sioul.text("supplies-code-none")
            return
        }
        scan.found(codes)
    }

    function openImage() {
        picker.open()
    }

    function paste() {
        scan.problem = ""
        reader.readClipboard()
    }

    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    width: Math.min(520, (parent ? scan.roomWidth : 520) - 2 * scan.theme.gap)
    height: Math.min(implicitHeight, (parent ? scan.roomHeight : 760) - 2 * scan.theme.gap)
    title: scan.sioul.text("supplies-code-title")

    // Ctrl+V pastes an image on the card.
    Shortcut {
        enabled: scan.opened
        sequences: [StandardKey.Paste]
        onActivated: scan.paste()
    }

    CodeReader {
        id: reader

        // An image's codes, read off the window's thread.
        onImageRead: codes => scan.fromImage(codes)
    }

    contentItem: ColumnLayout {
        spacing: 10

        // The camera, while the card is open on a phone and Android allows it.
        Loader {
            id: cameraView

            objectName: "codeCamera"
            visible: scan.camera && !scan.refused
            active: scan.camera && scan.opened && !scan.refused
            Layout.fillWidth: true
            Layout.preferredHeight: visible ? Math.min(scan.width, 420) : 0
            source: "CodeCamera.qml"
            onLoaded: {
                const camera = cameraView.item as CodeCamera
                camera.sioul = scan.sioul
                camera.theme = scan.theme
                camera.found.connect(codes => scan.found(codes))
                camera.refused.connect(() => scan.refused = true)
            }
        }
        // The camera refused: said once, calmly; an image instead.
        Label {
            objectName: "codeCameraRefused"
            visible: scan.camera && scan.refused
            Layout.fillWidth: true
            text: scan.sioul.text("supplies-camera-refused")
            wrapMode: Text.Wrap
            color: scan.theme.muted
        }
        // An image dropped on the card.
        Rectangle {
            visible: !scan.camera
            Layout.fillWidth: true
            Layout.preferredHeight: 120
            radius: 8
            color: drop.containsDrag ? scan.theme.hover : "transparent"
            border.color: scan.theme.muted
            border.width: 1

            Label {
                anchors.fill: parent
                anchors.margins: 12
                text: scan.sioul.text("supplies-code-drop")
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                color: scan.theme.muted
            }
            DropArea {
                id: drop

                anchors.fill: parent
                onDropped: event => {
                    if (event.hasUrls && event.urls.length > 0) {
                        scan.problem = ""
                        reader.readImage(event.urls[0])
                    }
                }
            }
        }
        Flow {
            Layout.fillWidth: true
            spacing: 6

            Button {
                objectName: "codeOpenImage"
                text: scan.sioul.text("supplies-code-open-image")
                icon.name: "document-open"
                icon.color: scan.theme.text
                highlighted: scan.refused
                onClicked: scan.openImage()
            }
            Button {
                objectName: "codePaste"
                visible: !scan.camera
                text: scan.sioul.text("supplies-code-paste")
                icon.name: "edit-paste"
                icon.color: scan.theme.text
                onClicked: scan.paste()
            }
        }
        // An image being read: a large photo takes a moment.
        BusyIndicator {
            objectName: "codeReading"
            visible: reader.reading
            running: reader.reading
            Layout.alignment: Qt.AlignHCenter
        }
        Label {
            visible: scan.problem !== ""
            Layout.fillWidth: true
            text: scan.problem
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            color: scan.theme.muted
        }
    }

    footer: DialogButtonBox {
        Button {
            text: scan.sioul.text("ui-close")
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
        }
        onRejected: scan.close()
    }

    FileDialog {
        id: picker

        fileMode: FileDialog.OpenFile
        nameFilters: [scan.sioul.text("supplies-code-images") + " (*.png *.jpg *.jpeg *.webp *.heic *.bmp *.gif)"]
        onAccepted: {
            scan.problem = ""
            reader.readImage(picker.selectedFile)
        }
    }
}
