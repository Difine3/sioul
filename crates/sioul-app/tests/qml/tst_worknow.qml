// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// "Work now" in the status line (StatusLine.qml; docs/areas.md, "Work now"),
// on a stand-in for Sioul: offered during a meal, in Free time and in the
// evening, on a computer's width and a phone's, one press asking it; not
// offered when the moment says it does not apply (work's hours, sleep, a
// pause, on already). Run by tools/qml-test.sh.

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import "../../qml"

Item {
    id: root

    width: 1000
    height: 200

    Theme {
        id: testTheme
    }

    QtObject {
        id: mock

        property string status: ""
        property string undoLine: ""
        property int worked: 0
        function text(key) { return key }
        function textWith(key, name, value) { return key + ": " + value }
        function textArgs(key, args) { return key }
        function textCounted(key, n) { return key }
        function workNow() { mock.worked += 1 }
        function weather() { return "{}" }
        function reach() { return "{}" }
    }

    QtObject {
        id: shell

        property bool compact: false
        property var moment: ({ quiet: true, sleep: false, time: "meals", reason: "meal", line: "Meal until 13:00.", work_now_until: "13:00" })
        property var offer: ({ kind: "", line: "", button: "" })
        property var pauses: ({ nothing: false, usual_end: "", moved_end: "", can_keep: false })
        property var undoMore: null
        property var everyDay: null
        property string lastDone: ""
        property string lastDoneSaid: ""
        property var lastDoneSupplies: null
        property string freeSaid: ""
        property var menuAt: null
    }

    Component {
        id: lineComponent

        StatusLine {
            width: root.width
            height: 36
            window: shell
            sioul: mock
            theme: testTheme
        }
    }

    TestCase {
        name: "WorkNow"
        when: windowShown

        function all(item, test, into) {
            const found = into || []
            if (!item)
                return found
            if (test(item))
                found.push(item)
            for (let i = 0; i < (item.children || []).length; ++i)
                all(item.children[i], test, found)
            return found
        }

        function button(line) {
            return all(line, i => i.objectName === "workNow")[0]
        }

        function test_work_now_is_one_press_whenever_it_applies() {
            for (const compact of [false, true]) {
                shell.compact = compact
                mock.worked = 0
                for (const moment of [
                    { quiet: true, sleep: false, time: "meals", reason: "meal", line: "Meal until 13:00.", work_now_until: "13:00" },
                    { quiet: true, sleep: false, time: "leisure", reason: "free-time", line: "Free time.", work_now_until: "22:00" },
                    { quiet: true, sleep: false, time: "leisure", reason: "evening", line: "Leisure until 22:00.", work_now_until: "22:00" }
                ]) {
                    shell.moment = moment
                    const line = createTemporaryObject(lineComponent, root)
                    waitForRendering(line)
                    const press = button(line)
                    verify(press !== undefined && press.visible, (compact ? "phone, " : "computer, ") + moment.reason + ": offered")
                    press.chosen()
                    line.destroy()
                }
                compare(mock.worked, 3, "one press each")
            }
            shell.compact = false
            for (const moment of [
                { quiet: false, sleep: false, time: "work", reason: "working", line: "", work_now_until: "" },
                { quiet: true, sleep: true, time: "sleep", reason: "sleep", line: "Sleep.", work_now_until: "" },
                { quiet: false, sleep: false, time: "work", reason: "work-now", line: "Work shown until 13:00.", work_now: true, work_now_until: "" }
            ]) {
                shell.moment = moment
                const line = createTemporaryObject(lineComponent, root)
                waitForRendering(line)
                verify(!button(line).visible, moment.reason + ": not offered")
            }
        }
    }
}
