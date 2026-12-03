// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// The capture bar under Sioul's web view of a bookmark (docs/bookmarks.md,
// "Capture"), and what drives a capture: one page, or a paginated list
// followed page after page, while the person watches.
//
// - At rest: "Capture this page" and "Capture the whole list", and the
//   bookmark it files into.
// - Running: "Page 7", Stop. Each page loads, then 2 s of calm, then the
//   view saves it as an archive (MHTML) into Sioul's held folder; Rust reads
//   it, keeps it sealed and says what next (`capturePage`): the next
//   page's address, loaded 4 s after the save (a page every 6 to 8 s, never
//   faster); the same text as before (the step has not shown yet: saved
//   again in 2 s); a challenge; the limit; the end.
// - Paused at a challenge: the only time the person is asked anything. The
//   page is not kept; each new load, and every 5 s, it is saved again, and
//   the capture goes on by itself once the page is no longer a check.
// - At 200 pages: "Go on for 200 more".
// - Ended: how many pages were kept and why it stopped; for a capture made
//   in a site's sign-in, a line saying agents cannot read it, and the switch.
//
// The view is given (`view`: its `url`, `save(path, format)`); the host
// calls `loaded(ok)` when a load ends and `saveDone(path, ok)` once the
// archive is written (BookmarkView.qml). This file imports no Qt WebEngine,
// so that its test runs on a stand-in view (tst_capturebar.qml).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Rectangle {
    id: bar

    // Sioul's backend (backend.rs): its words and what it does.
    required property var sioul
    // The window's colours, sizes and fonts (Theme.qml).
    required property var theme
    // The web view: its `url`, `save(path, format)`.
    property var view: null
    // The bookmark it files into: {id, title}.
    property var bookmark: null

    // "rest", "running", "paused" (a challenge), "limit", "ended".
    property string phase: "rest"
    // The capture's run (`captureStart`) and how it was asked ("page", "follow").
    property string run: ""
    property string how: "page"
    // Pages kept so far, and the address shown while saving.
    property int pages: 0
    // The end, as Rust says it: {pages, ended_by, ended, signed, site, open, capture}.
    property var end: null
    property string problem: ""
    // The archive asked of the view, waited for; how many asked (for its name).
    property string saving: ""
    property int saves: 0
    // A load that failed is tried once more, 10 s later.
    property bool retried: false

    // The pace (ms): calm after a load, between a save and the next page, a
    // failed load's second try, an unchanged page, a challenge's look. Tests shorten them.
    property int settleMs: 2000
    property int paceMs: 4000
    property int retryMs: 10000
    property int sameMs: 2000
    property int challengeMs: 5000

    // Read asked for the capture just made (the card opens its text).
    signal readAsked(string capture)
    // The capture ended: the page shows it in the bookmark's card.
    signal ended(var end)

    readonly property bool busy: bar.phase === "running" || bar.phase === "paused" || bar.phase === "limit"

    implicitHeight: row.implicitHeight + 12
    color: bar.theme.surface
    border.color: bar.theme.line

    // Starts a capture of the page shown: "page" or "follow".
    function start(how) {
        if (bar.busy || bar.view === null || bar.bookmark === null)
            return
        const started = JSON.parse(bar.sioul.captureStart(bar.bookmark.id, how, String(bar.view.url)))
        if (started.problem !== "") {
            bar.problem = started.problem
            return
        }
        bar.problem = ""
        bar.end = null
        bar.run = started.run
        bar.how = how
        bar.pages = 0
        bar.retried = false
        bar.phase = "running"
        // The page shown has loaded already: calm, then saved.
        settle.restart()
    }

    // Stop: the page under way dropped, the pages before kept.
    function stop() {
        if (!bar.busy)
            return
        bar.finish("stop")
    }

    function finish(by) {
        settle.stop()
        pace.stop()
        retry.stop()
        look.stop()
        bar.saving = ""
        const over = JSON.parse(bar.sioul.captureEnd(bar.run, by))
        bar.over(over)
    }

    function over(end) {
        bar.phase = "ended"
        bar.problem = end.step === "error" ? end.problem : ""
        bar.end = end.step === "error" ? null : end
        bar.run = ""
        if (bar.end !== null)
            bar.ended(bar.end)
    }

    // The host: a load of the view ended (`ok`: it succeeded).
    function loaded(ok) {
        if (!bar.busy || bar.phase === "limit")
            return
        if (!ok) {
            if (bar.phase === "paused")
                return
            if (bar.retried) {
                bar.finish("error")
                return
            }
            bar.retried = true
            retry.restart()
            return
        }
        bar.retried = false
        settle.restart()
    }

    // The view asked to save the page shown into the held folder.
    function save() {
        if (!bar.busy || bar.view === null)
            return
        bar.saves += 1
        bar.saving = bar.sioul.captureHold() + "/" + bar.run.replace(/[^0-9a-z-]/g, "-") + "-" + bar.saves + ".mhtml"
        bar.view.save(bar.saving, 2)
    }

    // The host: the archive asked is written (`ok`), or not; `written`, where the engine wrote it when it named it its own way.
    function saveDone(path, ok, written) {
        if (path !== bar.saving || !bar.busy)
            return
        bar.saving = ""
        if (!ok) {
            bar.finish("error")
            return
        }
        const step = JSON.parse(bar.sioul.capturePage(bar.run, written || path, String(bar.view.url)))
        if (step.step === "saved") {
            bar.pages = step.page
            bar.phase = "running"
            look.stop()
            if (step.next) {
                pace.next = step.next
                pace.restart()
            }
        } else if (step.step === "challenge") {
            bar.phase = "paused"
            look.restart()
        } else if (step.step === "unchanged") {
            same.restart()
        } else if (step.step === "limit") {
            bar.pages = step.page
            bar.phase = "limit"
        } else if (step.step === "ended") {
            bar.over(step)
        } else {
            bar.problem = step.problem || ""
            bar.finish("error")
        }
    }

    // "Go on for 200 more".
    function goOn() {
        if (bar.phase !== "limit")
            return
        const next = bar.sioul.captureGoOn(bar.run)
        if (next === "") {
            bar.finish("end")
            return
        }
        bar.phase = "running"
        pace.next = next
        pace.restart()
    }

    // The view leaves (closed, another bookmark): a capture under way ends there, its pages kept.
    function leave() {
        if (bar.busy)
            bar.finish("closed")
    }

    Timer {
        id: settle

        interval: bar.settleMs
        onTriggered: bar.save()
    }
    Timer {
        id: pace

        property string next: ""

        interval: bar.paceMs
        onTriggered: {
            if (bar.phase === "running" && bar.view !== null)
                bar.view.url = pace.next
        }
    }
    Timer {
        id: retry

        interval: bar.retryMs
        onTriggered: {
            if (bar.busy && bar.view !== null)
                bar.view.url = String(bar.view.url)
        }
    }
    Timer {
        id: same

        interval: bar.sameMs
        onTriggered: bar.save()
    }
    // While paused: the page saved again now and then, in case the check passed without a new load.
    Timer {
        id: look

        interval: bar.challengeMs
        repeat: true
        onTriggered: {
            if (bar.phase === "paused" && bar.saving === "")
                bar.save()
        }
    }

    RowLayout {
        id: row

        anchors.fill: parent
        anchors.margins: 6
        anchors.leftMargin: bar.theme.gap
        anchors.rightMargin: bar.theme.gap
        spacing: 8

        // At rest.
        Button {
            objectName: "captureOne"
            visible: !bar.busy
            enabled: bar.view !== null && bar.bookmark !== null
            text: bar.sioul.text("bookmarks-capture-page")
            onClicked: bar.start("page")
        }
        Button {
            objectName: "captureList"
            visible: !bar.busy
            enabled: bar.view !== null && bar.bookmark !== null
            text: bar.sioul.text("bookmarks-capture-list")
            onClicked: bar.start("follow")
        }
        Label {
            objectName: "captureLine"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            color: bar.problem !== "" ? bar.theme.warm : (bar.phase === "paused" ? bar.theme.text : bar.theme.muted)
            text: {
                if (bar.problem !== "")
                    return bar.problem
                if (bar.phase === "running")
                    return bar.sioul.textWith("bookmarks-capture-running", "n", String(Math.max(1, bar.pages + 1)))
                if (bar.phase === "paused")
                    return bar.sioul.text("bookmarks-capture-challenge")
                if (bar.phase === "limit")
                    return bar.sioul.textWith("bookmarks-capture-limit", "n", String(bar.pages))
                if (bar.phase === "ended" && bar.end !== null)
                    return bar.sioul.textArgs("bookmarks-capture-ended", JSON.stringify({ n: bar.end.pages, title: bar.bookmark ? bar.bookmark.title : "" })) + " " + bar.end.ended
                return bar.bookmark !== null ? bar.sioul.textWith("bookmarks-capture-into", "title", bar.bookmark.title) : ""
            }
        }
        Button {
            objectName: "captureGoOn"
            visible: bar.phase === "limit"
            text: bar.sioul.text("bookmarks-capture-go-on")
            onClicked: bar.goOn()
        }
        Button {
            objectName: "captureStop"
            visible: bar.busy
            text: bar.sioul.text("bookmarks-capture-stop")
            onClicked: bar.stop()
        }
        Button {
            objectName: "captureRead"
            visible: bar.phase === "ended" && bar.end !== null && bar.end.pages > 0
            text: bar.sioul.text("bookmarks-read")
            onClicked: bar.readAsked(bar.end.capture)
        }
        // A capture made in a site's sign-in: agents cannot read it until it is opened, here, once.
        Switch {
            objectName: "captureAgents"
            visible: bar.phase === "ended" && bar.end !== null && bar.end.signed === true
            text: bar.theme.plain(bar.sioul.textWith("bookmarks-capture-signed", "site", bar.end && bar.end.site ? bar.end.site : ""))
            checked: bar.end !== null && bar.end.open === true
            onToggled: {
                const problem = bar.sioul.captureSet(bar.bookmark.id, bar.end.capture, checked ? "agents-open" : "agents-closed")
                if (problem !== "") {
                    bar.problem = problem
                    checked = !checked
                }
            }
        }
    }
}
