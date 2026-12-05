// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// The camera of "Read a code" (CodeScan.qml), made only while that card is
// open: Android's permission asked once here, the back camera's frames given
// to ZXing-C++ (cpp/codereader.cpp) on a thread of its own, a frame drawn
// where to hold the code, the torch when the phone has one, and the zoom.
// Qt 6.11 on Android focuses by itself, continuously, with no macro mode
// and no tap to focus: a small code reads from farther with the zoom, so
// the view opens zoomed in (`startZoom`, measured on a phone: docs/supplies.md).

pragma ComponentBehavior: Bound

import QtQuick
import QtCore
import QtMultimedia
import QtQuick.Controls.Basic
import QtQuick.Layouts
import com.aurelienpierre.sioul

Item {
    id: view

    property var sioul: null
    property var theme: null
    // The zoom the view opens at: a small code (an 8 mm Data Matrix, a short
    // EAN) read from 15–20 cm, inside the lens's close focus.
    property real startZoom: 2.0
    readonly property bool granted: permission.status === Qt.PermissionStatus.Granted

    signal found(var codes)
    signal refused

    Component.onCompleted: {
        if (permission.status === Qt.PermissionStatus.Granted)
            return
        if (permission.status === Qt.PermissionStatus.Denied)
            Qt.callLater(() => view.refused())
        else
            permission.request()
    }

    CameraPermission {
        id: permission

        onStatusChanged: {
            if (permission.status === Qt.PermissionStatus.Denied)
                view.refused()
        }
    }

    CaptureSession {
        camera: Camera {
            id: camera

            active: view.granted && view.visible
            focusMode: Camera.FocusModeAuto
            torchMode: torch.checked ? Camera.TorchOn : Camera.TorchOff
            onActiveChanged: {
                if (camera.active)
                    camera.zoomFactor = Math.max(camera.minimumZoomFactor, Math.min(view.startZoom, camera.maximumZoomFactor))
            }
        }
        videoOutput: output
    }

    VideoOutput {
        id: output

        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectCrop
    }

    CodeReader {
        id: reader

        videoSink: output.videoSink
        active: camera.active
        onFound: codes => view.found(codes)
    }

    // Where to hold the code.
    Rectangle {
        anchors.centerIn: parent
        width: parent.width * 0.7
        height: parent.height * 0.45
        radius: 10
        color: "transparent"
        border.color: "white"
        border.width: 2
        opacity: 0.8
    }

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: 10
        width: parent.width - 24
        visible: view.granted
        text: view.sioul ? view.sioul.text("supplies-camera-hint") : ""
        wrapMode: Text.Wrap
        horizontalAlignment: Text.AlignHCenter
        color: "white"
        style: Text.Outline
        styleColor: "black"
    }

    RowLayout {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 8
        spacing: 8

        // The torch, when the phone has one; off at first.
        Button {
            id: torch

            objectName: "codeTorch"
            // Asked again once the camera runs: before, Android has not said what it has.
            visible: camera.active && camera.isTorchModeSupported(Camera.TorchOn)
            checkable: true
            text: view.sioul ? view.sioul.text("supplies-camera-torch") : ""
            icon.name: "flashlight-on"
        }
        Slider {
            id: zoom

            objectName: "codeZoom"
            Layout.fillWidth: true
            from: camera.minimumZoomFactor
            to: Math.max(camera.minimumZoomFactor, Math.min(camera.maximumZoomFactor, 6))
            value: camera.zoomFactor
            onMoved: camera.zoomFactor = zoom.value
            Accessible.name: view.sioul ? view.sioul.text("supplies-camera-zoom") : ""
        }
        Label {
            text: "×" + camera.zoomFactor.toFixed(1)
            color: "white"
            style: Text.Outline
            styleColor: "black"
        }
    }
}
