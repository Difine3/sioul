// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// Where a calendar, a list of tasks or an address book is kept, beside its
// name wherever it is listed (28 November 2026): a disk for one on this
// device only, a cloud for one on a server. Its words ("On this device only",
// "On example.org") are what a screen reader says of it and what its tip
// shows; nothing shows for something that is no such collection.

import QtQuick

Icon {
    id: mark

    // {here, words}, as Rust gives it (`vdir::Kept`); null: nothing shown.
    property var kept: null

    visible: mark.kept !== null && mark.kept !== undefined
    iconName: mark.kept && mark.kept.here ? "drive-harddisk" : "folder-cloud"
    size: 16
    tip: mark.kept ? mark.kept.words : ""
}
