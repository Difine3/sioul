// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// The focus session in a small window of its own that stays on top, on a
// computer: what it shows is FocusPanel.qml. Closing the window is stopping:
// the line to come back to first. A phone has no such window: the panel
// shows over the main window's pages (main.qml), and this file is left out of
// its build (build.rs, `desktop_only`).

import QtQuick

SioulWindow {
    id: focusWindow

    required property var sioul
    // The session, as the core keeps it (`focusSession`), parsed.
    property var session: null
    // The application is quitting: the session stays on disk, the window goes.
    property bool quitting: false
    // What the window shows, for the window's images.
    readonly property alias face: panel.face

    // Stopped here, and the day closed: the main window says where everything went.
    signal closeDay()

    // Quitting: the window goes, the session stays.
    function leave() {
        focusWindow.quitting = true
        focusWindow.close()
    }

    title: focusWindow.session ? focusWindow.session.title : focusWindow.sioul.text("focus-title")
    width: 320
    height: panel.implicitHeight
    minimumWidth: 280
    flags: Qt.Window | Qt.WindowStaysOnTopHint
    visible: focusWindow.session !== null

    onClosing: close => {
        if (focusWindow.quitting)
            return
        close.accepted = false
        panel.stopping = true
    }
    onVisibleChanged: {
        if (!focusWindow.visible || focusWindow.screen === null)
            return
        // Out of the way: the bottom right corner of its screen. The desktop's
        // available size spans every screen (a second one to the right would put
        // the window off any screen): kept within this one, above a panel.
        const screen = focusWindow.screen
        focusWindow.x = Math.min(screen.virtualX + screen.width, screen.desktopAvailableWidth) - focusWindow.width - 40
        focusWindow.y = Math.min(screen.virtualY + screen.height, screen.desktopAvailableHeight) - focusWindow.height - 60
    }

    FocusPanel {
        id: panel

        anchors.fill: parent
        sioul: focusWindow.sioul
        theme: focusWindow.theme
        session: focusWindow.session
        onCloseDay: focusWindow.closeDay()
        onWantsFront: focusWindow.raise()
    }
}
