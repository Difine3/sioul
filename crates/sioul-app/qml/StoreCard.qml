// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// "What Sioul keeps here" (docs/store.md, "Ways back"), in Settings ▸ Devices,
// on this device's own card (DevicesTab.qml; it left Sharing on 6 December
// 2026: it is about this device, not about sharing): whether what Sioul keeps on this device is sealed, how
// many earlier versions of each file it keeps (n), and the ways back to it
// (WaysBack.qml), each an option. On a profile in clear without a keyring,
// it says so and offers nothing. On a phone, the sealing is the person's
// choice, offered here with what it does, and so is the way back in clear
// (phonestore.rs): each runs away from the window, its progress shown, and
// when the sealing is not offered a line says why (`why`): never an empty card.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

ColumnLayout {
    id: card

    objectName: "storeCard"

    required property var sioul
    required property var theme
    // Read again when a sealing or a way back in clear ends.
    property int readings: 0
    readonly property var kept: card.readings >= 0 && typeof card.sioul.storeWays === "function" ? JSON.parse(card.sioul.storeWays() || "{}") : ({})
    // A phone's sealing and its way back (phonestore.rs): {line, offer, lost, unseal, busy, said, closing}.
    property var here: ({})
    readonly property bool working: (card.here.busy || "") !== "" || card.here.closing === true

    function look() {
        const was = card.working;
        card.here = typeof card.sioul.storeHere === "function" ? JSON.parse(card.sioul.storeHere() || "{}") : ({});
        if (was && !card.working)
            card.readings++;
    }

    Component.onCompleted: card.look()

    Timer {
        interval: 500
        repeat: true
        running: card.working
        onTriggered: card.look()
    }

    spacing: 8

    Label {
        Layout.fillWidth: true
        Layout.topMargin: 12
        text: card.sioul.text("store-card-title")
        font.bold: true
        color: card.theme.text
    }
    Label {
        objectName: "storeCardState"
        Layout.fillWidth: true
        text: card.sioul.text(card.kept.sealed ? "store-card-sealed" : "store-card-plain")
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: card.theme.text
    }
    // A phone: the offer, why it is not there, its progress, what it said, the way back in clear.
    Label {
        objectName: "storeHereOffer"
        visible: card.here.offer === true
        Layout.fillWidth: true
        text: card.sioul.text("store-phone-offer")
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        font.pixelSize: 13
        color: card.theme.muted
    }
    Button {
        objectName: "storeHereSeal"
        visible: card.here.offer === true
        text: card.sioul.text("store-phone-seal")
        onClicked: {
            card.sioul.sealStoreHere();
            card.look();
        }
    }
    // The sealing not offered, and nothing else here says why: a store already here that did not
    // open in this window, or starting again under way.
    Label {
        objectName: "storeHereWhy"
        visible: (card.here.why || "") !== ""
        Layout.fillWidth: true
        text: card.here.why || ""
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: card.theme.text
    }
    // A phone whose store's key is gone (the app's data moved to another phone): said, and
    // starting again offered, since a phone has no screen before the window to type a way back.
    Label {
        objectName: "storeHereLost"
        visible: card.here.lost === true
        Layout.fillWidth: true
        text: card.sioul.text("store-phone-lost")
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: card.theme.text
    }
    Button {
        objectName: "storeHereStartAgain"
        visible: card.here.lost === true
        text: card.sioul.text("store-phone-start-again")
        onClicked: {
            card.sioul.startAgainHere();
            card.look();
        }
    }
    Label {
        objectName: "storeHereProgress"
        visible: (card.here.line || "") !== ""
        Layout.fillWidth: true
        text: card.here.line || ""
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: card.theme.text
    }
    Label {
        objectName: "storeHereSaid"
        visible: (card.here.said || "") !== "" && (card.here.busy || "") === ""
        Layout.fillWidth: true
        text: card.here.said || ""
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: card.theme.text
    }
    // Sioul's lists still in the notes folder: in clear there until they move to Sioul's own folder.
    Label {
        objectName: "storeCardListsClear"
        visible: card.kept.lists_clear === true
        Layout.fillWidth: true
        text: card.sioul.text("store-lists-clear")
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: card.theme.warm
    }
    RowLayout {
        visible: card.kept.sealed === true
        Layout.fillWidth: true
        spacing: 8

        Label {
            Layout.fillWidth: true
            text: card.sioul.text("store-versions")
            wrapMode: Text.WordWrap
            color: card.theme.text
        }
        SpinBox {
            objectName: "storeCardVersions"
            from: 0
            to: 20
            value: card.kept.versions === undefined ? 2 : card.kept.versions
            onValueModified: card.sioul.setVersionsKept(value)
        }
    }
    Label {
        visible: card.kept.sealed === true
        Layout.fillWidth: true
        text: card.sioul.text("store-versions-help")
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        font.pixelSize: 13
        color: card.theme.muted
    }
    Loader {
        active: card.kept.sealed === true
        visible: active
        Layout.fillWidth: true

        sourceComponent: WaysBack {
            sioul: card.sioul
            theme: card.theme
        }
    }
    Label {
        visible: card.here.unseal === true
        Layout.fillWidth: true
        Layout.topMargin: 6
        text: card.sioul.text("store-phone-unseal-help")
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        font.pixelSize: 13
        color: card.theme.muted
    }
    Button {
        objectName: "storeHereUnseal"
        visible: card.here.unseal === true
        text: card.sioul.text("store-phone-unseal")
        onClicked: {
            card.sioul.unsealStoreHere();
            card.look();
        }
    }
}
