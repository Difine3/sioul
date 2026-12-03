// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

// Settings ▸ Rules (« Règles »; docs/rules.md, "The view"): one table, a
// row per rule and five columns: on or off, When (what happens), its
// conditions, Then (what it does), and a mark. A click on a column's head
// sorts by it, a second click the other way round; a search field and two
// filters (by what happens, by what it does) narrow the rows. On a phone
// the same columns fold into a row of two lines, and the column sorted by
// is chosen in a list. The keyboard browses it without a letter (BÉPO): Tab
// from the search to the filters, the heads and the table; in the table, Up
// and Down, Home and End, Page Up and Page Down, Enter to open, Space to
// turn on or off. A row opens its card (RuleEditor.qml): the rule, what it
// did lately, and at its foot Remove (Undo in the status line; a rule a
// newer Sioul wrote, which cannot be put back, asked first). A rule kept in
// its own place (a project's route, a budget's mail rule, Mail's filters, a
// topic's senders) is a row too, marked ↗, opened where it is kept. A rule
// another one does already is marked = and says so under its row. Every
// sentence comes from the core (`rulesView`, one function: the card and the
// status line say the same words). "Add a rule…" offers its starts
// (RuleStart.qml).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

ColumnLayout {
    id: tab

    objectName: "rulesTab"

    required property var sioul
    required property var theme

    // What `rulesView` gives: {rows: [{id, kind, on, switchable, when, whenKey, whenOrder, conditions, then,
    // thenKey, thenName, mark, markText, sentence, problem, unknown, rule, open, openText, lately}],
    // presets: [{heading, presets}], readOnly, note, count, migrate, migrateText}.
    property var view: ({ rows: [], presets: [], readOnly: false, note: "", count: 0 })
    // The tab shown: your rules, or the presets.
    property string part: "own"
    // A rule a newer Sioul wrote, waiting for its removal to be confirmed.
    property string removing: ""
    // What converting the older settings would do, once asked (`rulesMigratePlan`), and whether it is shown.
    property var migratePlan: null
    property bool migrateShown: false
    // The words searched for, the "when" and the action the rows are narrowed to ("" any).
    property string query: ""
    property string whenFilter: ""
    property string thenFilter: ""
    // The column sorted by, and which way.
    property string sortKey: "when"
    property bool sortUp: true
    // On a phone: two lines a row, the sort chosen in a list.
    readonly property bool narrow: tab.width < 520
    // The table's columns, in order.
    readonly property var columns: [{ id: "on", text: "rules-col-on" }, { id: "when", text: "rules-col-when" }, { id: "conditions", text: "rules-col-conditions" }, { id: "then", text: "rules-col-then" }, { id: "mark", text: "rules-col-mark" }]
    readonly property int cellGap: tab.theme.labelGap
    // The editor, once made.
    readonly property var editor: editorLater.item
    // "Add a rule…"'s card, once made (the window's pictures).
    readonly property var starts: startLater.item

    // What happens and what is done, each once, for the filters: {id, name, available}.
    readonly property var triggers: tab.distinct("whenKey", "when", "whenOrder")
    readonly property var actions: tab.distinct("thenKey", "thenName", "thenName")
    // The rows the words and the filters keep, in the order chosen.
    readonly property var shown: {
        const words = tab.folded(tab.query.trim())
        const kept = (tab.view.rows || []).filter(r => (tab.whenFilter === "" || r.whenKey === tab.whenFilter) && (tab.thenFilter === "" || r.thenKey === tab.thenFilter) && (words === "" || tab.folded([r.sentence, r.when, r.conditions, r.then, r.markText].join(" ")).includes(words)))
        const key = tab.sortKey
        const way = tab.sortUp ? 1 : -1
        const text = (a, b) => String(a).localeCompare(String(b))
        const by = (a, b) => {
            switch (key) {
            case "on":
                return (a.on === b.on ? 0 : a.on ? -1 : 1)
            case "conditions":
                return text(a.conditions, b.conditions)
            case "then":
                return text(a.then, b.then)
            case "mark":
                return text(a.mark, b.mark)
            default:
                return a.whenOrder - b.whenOrder
            }
        }
        // Ties in what happens, then in the words: the same order every time.
        return kept.slice().sort((a, b) => way * by(a, b) || a.whenOrder - b.whenOrder || text(a.conditions, b.conditions) || text(a.then, b.then) || text(a.id, b.id))
    }

    function reload() {
        tab.view = JSON.parse(tab.sioul.rulesView() || "null") || tab.view
        // A card open on a row: what it did lately, as it stands now.
        if (tab.editor && tab.editor.opened && tab.editor.row)
            tab.editor.row = (tab.view.rows || []).find(r => r.id === tab.editor.row.id) || tab.editor.row
        if ((tab.view.presets || []).length === 0)
            tab.part = "own"
    }

    // Words compared without case or accents.
    function folded(text) {
        let out = String(text || "").toLowerCase()
        try {
            out = out.normalize("NFD").replace(/[̀-ͯ]/g, "")
        } catch (e) {}
        return out
    }

    // Each value of a row's key once, named, in the order of `order`.
    function distinct(key, name, order) {
        const seen = {}
        const out = []
        for (const row of tab.view.rows || []) {
            if (seen[row[key]])
                continue
            seen[row[key]] = true
            out.push({ id: row[key], name: row[name], available: true, order: row[order] })
        }
        return out.sort((a, b) => (typeof a.order === "number" ? a.order - b.order : String(a.order).localeCompare(String(b.order))))
    }

    // A column's width on a computer: the switch's and the mark's fixed, the words' shared.
    function widthOf(id) {
        const fixed = { on: 52, mark: 44 }
        if (fixed[id] !== undefined)
            return fixed[id]
        const words = Math.max(120, tab.width - fixed.on - fixed.mark - 4 * tab.cellGap)
        return Math.floor(words * (id === "when" ? 0.24 : 0.38))
    }

    // A mark as the table draws it.
    function glyph(mark) {
        return ({ twin: "=", kept: "↗", star: "★", changed: "☆" })[mark] || ""
    }

    // A column's head pressed: sorted by it, or the other way round.
    function sortBy(id) {
        if (tab.sortKey === id)
            tab.sortUp = !tab.sortUp
        else {
            tab.sortKey = id
            tab.sortUp = true
        }
    }

    // A row kept in view in the page that scrolls it.
    function reveal(item) {
        if (!item)
            return
        let up = tab.parent
        while (up && !(up instanceof Flickable))
            up = up.parent
        const flick = up as Flickable
        if (flick === null)
            return
        const top = item.mapToItem(flick.contentItem, 0, 0).y
        if (top < flick.contentY)
            flick.contentY = Math.max(0, top - 8)
        else if (top + item.height > flick.contentY + flick.height)
            flick.contentY = Math.min(flick.contentHeight - flick.height, top + item.height - flick.height + 8)
    }

    // A row's switch: the rule on or off, said by Sioul; the table read again.
    function toggle(row) {
        if (row.switchable !== true || tab.view.readOnly)
            return
        tab.sioul.setRuleOn(row.id, !(row.on !== false))
        tab.reload()
    }

    // A row opened: yours in its card; one kept elsewhere where it is kept.
    function openRow(row) {
        if (row.kind === "kept") {
            if (row.open)
                tab.sioul.reminderOpened(row.open.kind, row.open.uri || "", row.open.key || "")
            return
        }
        editorLater.now().edit(row.rule, tab.view.readOnly || row.unknown === true, row)
    }

    // A rule shown only, in the same editor (a preset Sioul runs its own way today).
    function show(rule) {
        editorLater.now().edit(rule, true)
    }

    // A preset's row pressed: its parameters in the editor, where the engine runs it; else
    // where its setting lives; else the rule shown, with its copy offered under it.
    function openPreset(preset) {
        if (preset.edit)
            tab.edit(preset.rule)
        else if (preset.open)
            tab.sioul.reminderOpened(preset.open.kind, "", "")
        else
            tab.show(preset.rule)
    }

    // A rule to change, or a new one (null), or a draft made elsewhere.
    function edit(rule) {
        editorLater.now().edit(rule)
    }

    // Removed at once with Undo; one a newer Sioul wrote, which nothing here can put back, asked first.
    function remove(row) {
        if (row.unknown) {
            tab.removing = row.id
            confirmLater.now().ask(tab.sioul.text("rules-remove-newer-title"), tab.sioul.text("rules-remove-newer"), tab.sioul.text("rules-remove-for-good"))
            return
        }
        tab.sioul.removeRule(row.id)
    }

    // A start chosen in "Add a rule…": the editor on a blank rule, a message's draft, a preset's copy.
    function startFrom(kind, id) {
        if (kind === "nothing") {
            tab.edit(null)
            return
        }
        const draft = JSON.parse((kind === "message" ? tab.sioul.ruleFromMessage(id) : tab.sioul.ruleFromPreset(id)) || "null")
        if (draft === null || draft.error) {
            tab.sioul.status = draft ? draft.error : ""
            return
        }
        tab.edit(draft)
    }

    // "Add a rule…": its starts.
    function add() {
        startLater.now().ask()
    }

    // "Add a rule…" closed, if it was ever opened (the window's pictures).
    function closeStart() {
        startLater.close()
    }

    // A rule's row, by its id (tests and the window's pictures).
    function line(id) {
        for (let i = 0; i < rowsRepeater.count; i++) {
            const item = rowsRepeater.itemAt(i)
            if (item && item.objectName === "rule:" + id)
                return item
        }
        return null
    }

    Layout.fillWidth: true
    spacing: tab.theme.rowGap
    Component.onCompleted: tab.reload()

    Connections {
        target: tab.sioul

        // The rules or what they did changed, here or on another device.
        function onRulesChanged() {
            tab.reload()
        }
    }

    // Your rules, and the presets, a conscious choice away.
    Tabs {
        objectName: "rulesTabs"
        visible: tab.view.presets.length > 0
        Layout.fillWidth: true
        theme: tab.theme
        name: tab.sioul.text("settings-tab-rules")
        model: tab.view.presets.length > 0 ? [{ id: "own", text: tab.sioul.text("rules-tab-own") }, { id: "presets", text: tab.sioul.text("rules-tab-presets") }] : []
        current: tab.part
        onChosen: id => tab.part = id
    }

    Label {
        Layout.fillWidth: true
        text: tab.sioul.text(tab.part === "own" ? "rules-about" : "rules-presets-about")
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        font.pixelSize: 13
        lineHeight: 1.25
        color: tab.theme.muted
    }
    // Written by a newer Sioul, or not read: said once, nothing changed here.
    Label {
        objectName: "rulesNote"
        visible: tab.view.note !== ""
        Layout.fillWidth: true
        text: tab.view.note
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: tab.theme.warm
    }

    // Older settings that can become rules: one calm line, what changes seen first, converted on a press.
    ColumnLayout {
        objectName: "rulesMigrate"
        visible: tab.part === "own" && tab.view.migrate > 0 && !tab.view.readOnly
        Layout.fillWidth: true
        spacing: tab.theme.labelGap

        Label {
            Layout.fillWidth: true
            text: tab.view.migrateText || ""
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            color: tab.theme.text
        }
        Flow {
            Layout.fillWidth: true
            spacing: tab.theme.labelGap

            Button {
                objectName: "rulesMigrateSee"
                text: tab.sioul.text("rules-migrate-see")
                onClicked: {
                    tab.migratePlan = JSON.parse(tab.sioul.rulesMigratePlan() || "null")
                    tab.migrateShown = true
                }
            }
            Button {
                objectName: "rulesMigrateConvert"
                text: tab.sioul.text("rules-migrate-convert")
                onClicked: {
                    tab.sioul.rulesMigrate()
                    tab.migrateShown = false
                    tab.reload()
                }
            }
        }
        // What changes: each setting that becomes a rule, then each that stays and why.
        Repeater {
            model: tab.migrateShown && tab.migratePlan ? tab.migratePlan.becomes : []

            delegate: Label {
                required property var modelData

                Layout.fillWidth: true
                text: "•  " + modelData.sentence
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                font.pixelSize: 13
                color: tab.theme.text
            }
        }
        Label {
            visible: tab.migrateShown && tab.migratePlan !== null && tab.migratePlan.stays.length > 0
            Layout.fillWidth: true
            text: tab.sioul.text("rules-migrate-stays")
            font.weight: Font.DemiBold
            color: tab.theme.muted
        }
        Repeater {
            model: tab.migrateShown && tab.migratePlan ? tab.migratePlan.stays : []

            delegate: Label {
                required property var modelData

                Layout.fillWidth: true
                text: "•  " + modelData.sentence + " " + modelData.why
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                font.pixelSize: 13
                color: tab.theme.muted
            }
        }
    }

    Button {
        objectName: "rulesAdd"
        visible: tab.part === "own"
        enabled: !tab.view.readOnly
        Layout.alignment: Qt.AlignLeft
        implicitWidth: implicitContentWidth + leftPadding + rightPadding
        text: "+  " + tab.sioul.text("rules-add")
        onClicked: tab.add()
    }

    // Nothing yet: one line that invites.
    Label {
        objectName: "rulesNone"
        visible: tab.part === "own" && tab.view.rows.length === 0
        Layout.fillWidth: true
        text: tab.sioul.text("rules-none")
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: tab.theme.muted
    }


    // A few words, what happens and what it does: the rows shown narrowed.
    Flow {
        objectName: "rulesFind"
        visible: tab.part === "own" && tab.view.rows.length > 0
        Layout.fillWidth: true
        spacing: tab.theme.labelGap

        TextField {
            id: searchField

            objectName: "rulesSearch"
            width: tab.narrow ? tab.width : Math.min(320, tab.width)
            placeholderText: tab.sioul.text("rules-search")
            Accessible.name: placeholderText
            onTextEdited: tab.query = text
            // Down: into the table, on its first row.
            Keys.onDownPressed: table.enter()
        }
        RuleCombo {
            objectName: "rulesFilterWhen"
            sioul: tab.sioul
            theme: tab.theme
            width: tab.narrow ? tab.width : implicitWidth
            things: [{ id: "", name: tab.sioul.text("rules-filter-any-when"), available: true }].concat(tab.triggers)
            chosen: tab.whenFilter
            Accessible.name: tab.sioul.text("rules-filter-when")
            onPicked: id => tab.whenFilter = id
        }
        RuleCombo {
            objectName: "rulesFilterThen"
            sioul: tab.sioul
            theme: tab.theme
            width: tab.narrow ? tab.width : implicitWidth
            things: [{ id: "", name: tab.sioul.text("rules-filter-any-then"), available: true }].concat(tab.actions)
            chosen: tab.thenFilter
            Accessible.name: tab.sioul.text("rules-filter-then")
            onPicked: id => tab.thenFilter = id
        }
    }

    // The columns' heads: each sorts the table by its column, again the other way round.
    RowLayout {
        objectName: "rulesHead"
        visible: tab.part === "own" && tab.view.rows.length > 0 && !tab.narrow
        Layout.fillWidth: true
        spacing: tab.cellGap

        Repeater {
            model: tab.columns

            delegate: Button {
                id: head

                required property var modelData

                objectName: "rulesSort:" + head.modelData.id
                Layout.preferredWidth: tab.widthOf(head.modelData.id)
                flat: true
                leftPadding: 2
                rightPadding: 2
                font.weight: tab.sortKey === head.modelData.id ? Font.DemiBold : Font.Normal
                text: tab.sioul.text(head.modelData.text) + (tab.sortKey === head.modelData.id ? (tab.sortUp ? "  ▲" : "  ▼") : "")
                Accessible.name: tab.sioul.text(head.modelData.text) + ", " + tab.sioul.text("rules-sort-by")
                contentItem: Label {
                    text: head.text
                    textFormat: Text.PlainText
                    font: head.font
                    elide: Text.ElideRight
                    horizontalAlignment: Text.AlignLeft
                    color: tab.theme.muted
                }
                onClicked: tab.sortBy(head.modelData.id)
                Keys.onReturnPressed: tab.sortBy(head.modelData.id)
                Keys.onEnterPressed: tab.sortBy(head.modelData.id)
            }
        }
    }
    // On a phone: the column it is sorted by, chosen in a list, and its way round.
    RowLayout {
        objectName: "rulesSortNarrow"
        visible: tab.part === "own" && tab.view.rows.length > 0 && tab.narrow
        Layout.fillWidth: true
        spacing: tab.theme.labelGap

        RuleCombo {
            Layout.fillWidth: true
            sioul: tab.sioul
            theme: tab.theme
            things: tab.columns.map(c => ({ id: c.id, name: tab.sioul.text("rules-sort-by") + " " + tab.sioul.text(c.text).toLowerCase(), available: true }))
            chosen: tab.sortKey
            Accessible.name: tab.sioul.text("rules-sort-by")
            onPicked: id => {
                tab.sortKey = id
                tab.sortUp = true
            }
        }
        Button {
            objectName: "rulesSortWay"
            text: tab.sortUp ? "▲" : "▼"
            Accessible.name: tab.sioul.text(tab.sortUp ? "rules-sort-up" : "rules-sort-down")
            onClicked: tab.sortUp = !tab.sortUp
        }
    }

    // Nothing the words or the filters keep: said once.
    Label {
        objectName: "rulesNoneFound"
        visible: tab.part === "own" && tab.view.rows.length > 0 && tab.shown.length === 0
        Layout.fillWidth: true
        text: tab.sioul.text("rules-none-found")
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: tab.theme.muted
    }

    // The rows. The keyboard: Tab reaches the table on its current row; Up and Down move,
    // Home and End go to the ends, Page Up and Page Down by ten; Enter opens the row's card;
    // Space turns the rule on or off. No letter does anything (BÉPO).
    FocusScope {
        id: table

        objectName: "rulesTable"
        visible: tab.part === "own" && tab.shown.length > 0
        Layout.fillWidth: true
        implicitHeight: rowsColumn.implicitHeight
        activeFocusOnTab: true
        Accessible.role: Accessible.Table
        Accessible.name: tab.sioul.text("settings-tab-rules")

        // The row the keyboard is on, by its place among the rows shown.
        property int current: 0

        // From the search field: the first row.
        function enter() {
            table.current = 0
            table.forceActiveFocus()
        }
        function move(by) {
            if (tab.shown.length === 0)
                return
            table.current = Math.max(0, Math.min(tab.shown.length - 1, table.current + by))
            Qt.callLater(() => tab.reveal(rowsRepeater.itemAt(table.current)))
        }

        Keys.onUpPressed: event => {
            if (table.current === 0)
                searchField.forceActiveFocus()
            else
                table.move(-1)
        }
        Keys.onDownPressed: table.move(1)
        Keys.onPressed: event => {
            if (event.key === Qt.Key_Home) {
                table.move(-tab.shown.length)
                event.accepted = true
            } else if (event.key === Qt.Key_End) {
                table.move(tab.shown.length)
                event.accepted = true
            } else if (event.key === Qt.Key_PageUp) {
                table.move(-10)
                event.accepted = true
            } else if (event.key === Qt.Key_PageDown) {
                table.move(10)
                event.accepted = true
            } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                if (tab.shown[table.current])
                    tab.openRow(tab.shown[table.current])
                event.accepted = true
            } else if (event.key === Qt.Key_Space) {
                if (tab.shown[table.current])
                    tab.toggle(tab.shown[table.current])
                event.accepted = true
            }
        }
        onActiveFocusChanged: {
            if (activeFocus && table.current >= tab.shown.length)
                table.current = Math.max(0, tab.shown.length - 1)
        }

        ColumnLayout {
            id: rowsColumn

            width: table.width
            spacing: 0

            Repeater {
                id: rowsRepeater

                model: tab.shown

                // One rule: on a computer one line of five columns, on a phone the same in two lines.
                delegate: Rectangle {
                    id: line

                    required property var modelData
                    required property int index
                    readonly property var row: line.modelData
                    readonly property bool isCurrent: table.current === line.index
                    readonly property bool on: line.row.on !== false

                    objectName: "rule:" + line.row.id
                    Layout.fillWidth: true
                    implicitHeight: lineColumn.implicitHeight + 2 * tab.theme.labelGap
                    radius: tab.theme.radius
                    color: line.isCurrent && table.activeFocus ? tab.theme.chosenTint : hover.hovered ? tab.theme.hover : "transparent"
                    border.width: line.isCurrent && table.activeFocus ? 1 : 0
                    border.color: tab.theme.focusEdge
                    Accessible.role: Accessible.Row
                    Accessible.name: line.row.sentence + (line.row.markText ? ". " + line.row.markText : "") + (line.on ? "" : ". " + tab.sioul.text("rules-off"))

                    HoverHandler {
                        id: hover

                        cursorShape: Qt.PointingHandCursor
                    }
                    TapHandler {
                        onTapped: {
                            table.current = line.index
                            tab.openRow(line.row)
                        }
                    }
                    // A line between rows.
                    Rectangle {
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        height: 1
                        color: tab.theme.line
                    }

                    ColumnLayout {
                        id: lineColumn

                        x: 0
                        y: tab.theme.labelGap
                        width: line.width
                        spacing: 2

                        // A computer: the five columns.
                        RowLayout {
                            visible: !tab.narrow
                            Layout.fillWidth: true
                            spacing: tab.cellGap

                            Item {
                                Layout.preferredWidth: tab.widthOf("on")
                                Layout.alignment: Qt.AlignTop
                                implicitHeight: wideSwitch.implicitHeight

                                Switch {
                                    id: wideSwitch

                                    objectName: "ruleSwitch"
                                    visible: line.row.switchable === true
                                    focusPolicy: Qt.NoFocus
                                    checked: line.on
                                    Accessible.name: tab.sioul.text("rules-switch")
                                    ToolTip.visible: hovered
                                    ToolTip.text: tab.sioul.text("rules-switch")
                                    ToolTip.delay: 400
                                    onToggled: {
                                        table.current = line.index
                                        tab.toggle(line.row)
                                    }
                                }
                            }
                            Label {
                                objectName: "ruleWhen"
                                Layout.preferredWidth: tab.widthOf("when")
                                Layout.alignment: Qt.AlignTop
                                text: line.row.when
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: line.on ? tab.theme.text : tab.theme.muted
                            }
                            Label {
                                objectName: "ruleConditions"
                                Layout.preferredWidth: tab.widthOf("conditions")
                                Layout.alignment: Qt.AlignTop
                                text: line.row.conditions || "—"
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: line.on ? tab.theme.text : tab.theme.muted
                            }
                            Label {
                                objectName: "ruleThen"
                                Layout.preferredWidth: tab.widthOf("then")
                                Layout.alignment: Qt.AlignTop
                                text: line.row.then
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: line.on ? tab.theme.text : tab.theme.muted
                            }
                            Label {
                                objectName: "ruleMark"
                                Layout.preferredWidth: tab.widthOf("mark")
                                Layout.alignment: Qt.AlignTop
                                horizontalAlignment: Text.AlignHCenter
                                text: tab.glyph(line.row.mark)
                                textFormat: Text.PlainText
                                color: line.row.mark === "twin" ? tab.theme.warm : tab.theme.accent
                                Accessible.name: line.row.markText || ""
                                ToolTip.visible: markHover.hovered && text !== ""
                                ToolTip.text: tab.theme.plain(line.row.markText || "")
                                ToolTip.delay: 300

                                HoverHandler {
                                    id: markHover
                                }
                            }
                        }

                        // A phone: what happens and the mark, then its conditions and what it does.
                        RowLayout {
                            visible: tab.narrow
                            Layout.fillWidth: true
                            spacing: tab.theme.labelGap

                            Switch {
                                objectName: "ruleSwitchNarrow"
                                visible: line.row.switchable === true
                                Layout.alignment: Qt.AlignTop
                                focusPolicy: Qt.NoFocus
                                checked: line.on
                                Accessible.name: tab.sioul.text("rules-switch")
                                onToggled: {
                                    table.current = line.index
                                    tab.toggle(line.row)
                                }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                // What the row leaves it: its words wrap, never widening the row.
                                Layout.preferredWidth: 0
                                spacing: 2

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: tab.theme.labelGap

                                    Label {
                                        Layout.fillWidth: true
                                        Layout.preferredWidth: 0
                                        text: line.row.when
                                        textFormat: Text.PlainText
                                        wrapMode: Text.Wrap
                                        font.weight: Font.DemiBold
                                        color: line.on ? tab.theme.text : tab.theme.muted
                                    }
                                    Label {
                                        objectName: "ruleMarkNarrow"
                                        visible: text !== ""
                                        Layout.alignment: Qt.AlignTop
                                        text: tab.glyph(line.row.mark)
                                        textFormat: Text.PlainText
                                        color: line.row.mark === "twin" ? tab.theme.warm : tab.theme.accent
                                        Accessible.name: line.row.markText || ""
                                    }
                                }
                                Label {
                                    objectName: "ruleWords"
                                    Layout.fillWidth: true
                                    text: (line.row.conditions ? line.row.conditions + " → " : "") + line.row.then
                                    textFormat: Text.PlainText
                                    wrapMode: Text.Wrap
                                    font.pixelSize: 13
                                    lineHeight: 1.15
                                    color: line.on ? tab.theme.text : tab.theme.muted
                                }
                            }
                        }

                        // Why it cannot run, or that another rule does it already: under the row, whole.
                        Label {
                            objectName: "ruleProblem"
                            visible: text !== ""
                            Layout.fillWidth: true
                            Layout.leftMargin: tab.narrow ? 0 : tab.widthOf("on") + tab.cellGap
                            text: line.row.problem || (line.row.mark === "twin" ? line.row.markText : "")
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            font.pixelSize: 13
                            color: tab.theme.warm
                        }
                    }
                }
            }
        }
    }

    // The presets, grouped by what they watch: each its written sentence, off said
    // in words, a link to where its setting lives, and a copy where Sioul can run it.
    Repeater {
        model: tab.part === "presets" ? tab.view.presets : []

        delegate: Section {
            id: presetGroup

            required property var modelData
            required property int index

            objectName: "presetsGroup:" + presetGroup.index
            Layout.fillWidth: true
            Layout.topMargin: tab.theme.labelGap
            theme: tab.theme
            title: presetGroup.modelData.heading
            body.spacing: tab.theme.rowGap

            Repeater {
                model: presetGroup.modelData.presets

                delegate: ColumnLayout {
                    id: preset

                    required property var modelData

                    objectName: "preset:" + preset.modelData.id
                    Layout.fillWidth: true
                    spacing: 2

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: tab.theme.labelGap

                        // Its switch, here alone, for one the engine runs.
                        Switch {
                            objectName: "presetSwitch"
                            visible: preset.modelData.engine === true
                            Layout.alignment: Qt.AlignTop
                            checked: !preset.modelData.off
                            Accessible.name: tab.sioul.text("rules-preset-switch")
                            ToolTip.visible: hovered
                            ToolTip.text: tab.sioul.text("rules-preset-switch")
                            ToolTip.delay: 400
                            onToggled: {
                                tab.sioul.setPresetOn(preset.modelData.id, checked)
                                tab.reload()
                            }
                        }
                        Label {
                            objectName: "presetWords"
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            text: preset.modelData.sentence

                            // Every preset opens: its parameters, its setting, or the rule shown.
                            HoverHandler {
                                cursorShape: Qt.PointingHandCursor
                            }
                            TapHandler {
                                onTapped: tab.openPreset(preset.modelData)
                            }
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            lineHeight: 1.2
                            color: preset.modelData.off ? tab.theme.muted : tab.theme.text
                        }
                    }
                    // Its choices: which calls make a task.
                    Repeater {
                        model: preset.modelData.choices || []

                        delegate: WrapCheckBox {
                            id: choice

                            required property var modelData

                            objectName: "presetChoice:" + choice.modelData.id
                            Layout.fillWidth: true
                            Layout.leftMargin: tab.narrow ? 0 : 52
                            enabled: !preset.modelData.off
                            checked: choice.modelData.on
                            text: choice.modelData.text
                            onToggled: {
                                tab.sioul.setPresetChoice(preset.modelData.id, choice.modelData.id, checked)
                                tab.reload()
                            }
                        }
                    }
                    Label {
                        objectName: "presetOff"
                        visible: preset.modelData.off && preset.modelData.engine !== true
                        Layout.fillWidth: true
                        text: tab.sioul.text("rules-preset-off")
                        textFormat: Text.PlainText
                        wrapMode: Text.Wrap
                        font.pixelSize: 13
                        color: tab.theme.muted
                    }
                    Link {
                        objectName: "presetWhere"
                        visible: !!preset.modelData.open
                        Layout.fillWidth: true
                        theme: tab.theme
                        font.pixelSize: 13
                        text: preset.modelData.openText || ""
                        onActivated: tab.sioul.reminderOpened(preset.modelData.open.kind, "", "")
                    }
                    Button {
                        objectName: "presetEdit"
                        visible: preset.modelData.edit === true
                        Layout.alignment: Qt.AlignLeft
                        text: tab.sioul.text("ui-edit")
                        onClicked: tab.edit(preset.modelData.rule)
                    }
                    Button {
                        objectName: "presetCopy"
                        visible: preset.modelData.offered === true
                        Layout.alignment: Qt.AlignLeft
                        text: tab.sioul.text("rules-preset-copy")
                        onClicked: tab.startFrom("preset", preset.modelData.id)
                    }
                }
            }
        }
    }


    Later {
        id: editorLater

        sourceComponent: Component {
            RuleEditor {
                sioul: tab.sioul
                theme: tab.theme
                onSaved: tab.reload()
                onRemoveAsked: row => tab.remove(row)
            }
        }
    }

    Later {
        id: startLater

        sourceComponent: Component {
            RuleStart {
                sioul: tab.sioul
                theme: tab.theme
                onChosen: (kind, id) => tab.startFrom(kind, id)
            }
        }
    }

    // Removing a rule a newer Sioul wrote: asked once, since it cannot be put back.
    Later {
        id: confirmLater

        sourceComponent: Component {
            ConfirmDialog {
                sioul: tab.sioul
                theme: tab.theme
                onConfirmed: {
                    tab.sioul.removeRule(tab.removing)
                    tab.removing = ""
                }
            }
        }
    }
}
