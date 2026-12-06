// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// A phone's sealing on the card "What Sioul keeps here" (StoreCard.qml,
// phonestore.rs), on a stand-in for Sioul: in clear, the offer and what it
// does; pressed, the progress shown while it runs, then what it said and the
// card read again as sealed; sealed, the way back in clear, its progress,
// and nothing more offered while Sioul closes; a store whose key is gone,
// said, and starting again offered instead of the sealing; a store already
// here that did not open, the sealing not offered and a line saying why.
// Run by tools/qml-test.sh.

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import "../../qml"

Item {
    id: root

    width: 400
    height: 900

    Theme {
        id: testTheme
    }

    QtObject {
        id: mock

        property bool sealed: false
        property string busy: ""
        property string said: ""
        property bool closing: false
        property bool lost: false
        // A store here that did not open in this window: the sealing not offered, a line says why.
        property bool waiting: false
        property int startedAgain: 0
        property int seals: 0
        property int unseals: 0

        function text(key) {
            return key
        }
        function textWith(key, name, value) {
            return key + ":" + value
        }
        function storeWays() {
            return JSON.stringify({ sealed: mock.sealed, ways: [], stale: [], passphrase: "", sharing: false, versions: 2 })
        }
        function storeHere() {
            return JSON.stringify({ line: mock.busy === "" ? "" : mock.busy + " 3 of 8", offer: !mock.sealed && !mock.lost && !mock.waiting && mock.busy === "", why: mock.waiting && mock.busy === "" ? "store-phone-why-waiting" : mock.busy === "starting" ? "store-phone-why-starting" : "", lost: mock.lost && mock.busy === "" && !mock.closing, unseal: mock.sealed && mock.busy === "" && !mock.closing, busy: mock.busy, said: mock.said, closing: mock.closing })
        }
        function sealStoreHere() {
            mock.seals++
            mock.busy = "sealing"
            return true
        }
        function startAgainHere() {
            mock.startedAgain++
            mock.busy = "starting"
            return true
        }
        function unsealStoreHere() {
            mock.unseals++
            mock.busy = "unsealing"
            return true
        }
        function setVersionsKept(n) {
        }
        function keepPassphraseWay(passphrase, sharing) {
            return ""
        }
        function makeRecoveryCode() {
            return ""
        }
        function keepCardWay() {
            return ""
        }
        function forgetWay(kind) {
            return ""
        }
    }

    Component {
        id: cardMaker

        StoreCard {
            width: root.width
            sioul: mock
            theme: testTheme
        }
    }

    TestCase {
        name: "StoreHere"
        when: windowShown

        function find(item, name) {
            if (!item)
                return null
            if (item.objectName === name)
                return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; ++i) {
                const found = find(kids[i], name)
                if (found)
                    return found
            }
            return null
        }

        function init() {
            mock.sealed = false
            mock.busy = ""
            mock.said = ""
            mock.closing = false
            mock.lost = false
            mock.waiting = false
            mock.startedAgain = 0
            mock.seals = 0
            mock.unseals = 0
        }

        function test_the_offer_seals_and_the_card_reads_sealed_after() {
            const card = createTemporaryObject(cardMaker, root)
            verify(find(card, "storeHereOffer").visible, "the offer and what it does")
            verify(find(card, "storeHereSeal").visible)
            compare(find(card, "storeCardState").text, "store-card-plain")
            verify(!find(card, "storeHereUnseal").visible, "no way back from a phone in clear")
            mouseClick(find(card, "storeHereSeal"))
            compare(mock.seals, 1)
            verify(!find(card, "storeHereSeal").visible, "nothing offered while it runs")
            compare(find(card, "storeHereProgress").text, "sealing 3 of 8")
            // It ends: sealed, said, the card read again.
            mock.sealed = true
            mock.busy = ""
            mock.said = "store-phone-sealed"
            tryCompare(find(card, "storeCardState"), "text", "store-card-sealed", 3000)
            tryVerify(() => find(card, "storeHereSaid").visible, 3000, "what it said shown once it ended")
            compare(find(card, "storeHereSaid").text, "store-phone-sealed")
            verify(!find(card, "storeHereProgress").visible)
            tryVerify(() => find(card, "storeHereUnseal").visible, 3000, "the way back in clear offered: " + JSON.stringify(card.here))
        }

        function test_a_store_whose_key_is_gone_says_so_and_starts_again() {
            mock.lost = true
            const card = createTemporaryObject(cardMaker, root)
            verify(find(card, "storeHereLost").visible, "said plainly")
            compare(find(card, "storeHereLost").text, "store-phone-lost")
            verify(!find(card, "storeHereSeal").visible, "never the sealing offered over a store that is there")
            verify(!find(card, "storeHereUnseal").visible)
            mouseClick(find(card, "storeHereStartAgain"))
            compare(mock.startedAgain, 1)
            verify(!find(card, "storeHereStartAgain").visible, "nothing offered while it runs")
            mock.busy = ""
            mock.closing = true
            mock.said = "store-phone-started-again"
            tryCompare(find(card, "storeHereSaid"), "text", "store-phone-started-again", 3000)
            verify(!find(card, "storeHereStartAgain").visible && !find(card, "storeHereSeal").visible, "nothing more while Sioul closes")
        }

        // Never an empty card: the sealing not offered over a store already here, and a line says why.
        function test_the_card_says_why_the_sealing_is_not_offered() {
            mock.waiting = true
            const card = createTemporaryObject(cardMaker, root)
            verify(!find(card, "storeHereSeal").visible, "nothing to seal")
            verify(find(card, "storeHereWhy").visible)
            compare(find(card, "storeHereWhy").text, "store-phone-why-waiting")
            mock.waiting = false
            card.look()
            verify(!find(card, "storeHereWhy").visible, "offered: no line of why")
            verify(find(card, "storeHereSeal").visible)
        }

        function test_back_in_clear_then_nothing_while_sioul_closes() {
            mock.sealed = true
            const card = createTemporaryObject(cardMaker, root)
            verify(!find(card, "storeHereOffer").visible)
            mouseClick(find(card, "storeHereUnseal"))
            compare(mock.unseals, 1)
            compare(find(card, "storeHereProgress").text, "unsealing 3 of 8")
            mock.busy = ""
            mock.closing = true
            mock.said = "store-phone-unsealed"
            tryCompare(find(card, "storeHereSaid"), "text", "store-phone-unsealed", 3000)
            verify(!find(card, "storeHereUnseal").visible, "nothing more while Sioul closes")
            verify(!find(card, "storeHereSeal").visible)
        }
    }
}
