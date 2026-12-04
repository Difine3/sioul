// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// A prescription tied to its scanned paper (docs/health.md, "Prescriptions";
// TODO 32): its form (PrescriptionDialog.qml) offers None, then the
// wallet's papers, the Health family first; the paper tied comes chosen; a
// paper not found here is kept as it is; saving sends the paper chosen, ""
// for None. Run by tools/qml-test.sh.

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import "../../qml"

Item {
    id: root

    width: 412
    height: 891

    Theme {
        id: testTheme
    }

    // Made up: invented papers, no real person's.
    QtObject {
        id: mock

        property var saved: null

        function papers() {
            return JSON.stringify({ store: true, problem: "", families: [
                { id: "identity", label: "Identity", papers: [{ id: "passport", title: "Passport", kind_label: "Identity card" }] },
                { id: "health", label: "Health", papers: [{ id: "scan-1", title: "Prescription, Dr Martin", kind_label: "Prescription" }] }
            ] })
        }
        function savePrescription(id, edit) {
            mock.saved = JSON.parse(edit)
            return JSON.stringify({ id: id === "" ? "new" : id })
        }
        function text(key) {
            return key === "qt-locale" ? "en_GB" : key
        }
        function textWith(key, name, value) {
            return key + ": " + value
        }
        function textCounted(key, n) {
            return key + " " + n
        }
        function textArgs(key, args) {
            return key + " " + args
        }
    }

    PrescriptionDialog {
        id: form

        sioul: mock
        theme: testTheme
    }

    TestCase {
        name: "PrescriptionPaper"
        when: windowShown

        function box() {
            return findChild(form.contentItem, "prescriptionPaper")
        }

        function test_the_paper_tied_comes_chosen_and_is_saved() {
            form.edit({ id: "thyroid", title: "Thyroid", prescriber: "", note: "", paper: "scan-1", medicines: [] })
            const papers = form.papers.map(p => p.id)
            compare(papers, ["", "scan-1", "passport"], "None, then Health first")
            compare(box().currentIndex, 1)
            form.save()
            compare(mock.saved.paper, "scan-1")
            // Untied: None sends "".
            form.edit({ id: "thyroid", title: "Thyroid", paper: "scan-1", medicines: [] })
            box().currentIndex = 0
            form.save()
            compare(mock.saved.paper, "")
        }

        function test_a_paper_not_found_here_is_kept() {
            form.edit({ id: "thyroid", title: "Thyroid", paper: "gone-elsewhere", medicines: [] })
            compare(form.papers[form.papers.length - 1].id, "gone-elsewhere")
            compare(form.papers[box().currentIndex].id, "gone-elsewhere")
            form.save()
            compare(mock.saved.paper, "gone-elsewhere", "a wallet not readable here never unties it")
        }
    }
}
