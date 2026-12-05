// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! A blank profile, as a first start finds it (docs/notes-folder.md, "A blank
//! profile"): Sioul's four folders empty, no configuration, no list. Through
//! the functions the window calls, it makes one of each first thing a person
//! makes — a project, the task list new tasks go into, a note, a paper with
//! its file, a rule, a word, a budget, an account switched off — and checks
//! after each step that its file is there and reads back.
//!
//! Version 0.0.1 failed the first of them on Windows and on a phone ("New
//! project": `…\Notes\sioul-projects.toml: file not found`), unseen because
//! every test ran on a profile that already had its files. Run on every
//! system the CI builds on (Linux, Windows, macOS), in these shapes:
//! - the notes folder chosen and still empty, written as Qt's dialog gives it
//!   on Windows ("C:/Users/…/Notes", `/` separators);
//! - the notes folder chosen and missing (a drive not plugged in): said, and
//!   never made by a write;
//! - a blank phone, through the phone's own path (`config::Phone`, the
//!   window's first start `settle_phone_notes`, then `notes_folder_on` and
//!   `places_on`), then its notes moved to `Documents/Notes` with Android's
//!   access given, its lists staying private;
//! - a phone from before, its private `Notes` there: written down, never
//!   switched, and `Documents/Notes` refused while its lists are in it;
//! - the same first steps with Sioul's files sealed from the start (the store).
//!
//! Each shape gets folders of its own, made inside the stand-in folders the
//! runner gives (`config::stand_ins_only`): the tests here change the
//! process's variables, so they hold one lock and run one after the other.

use sioul_core::config::{self, Config, SettingValue};
use sioul_core::sealed::files;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// The variables are the process's: one shape at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

const FOLDERS: [(&str, &str); 4] = [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_STATE_HOME", "state"), ("XDG_CACHE_HOME", "cache")];

/// The four stand-in folders the runner gave, as they were at the start.
fn runners() -> &'static [std::ffi::OsString; 4] {
    static RUNNERS: OnceLock<[std::ffi::OsString; 4]> = OnceLock::new();
    RUNNERS.get_or_init(|| {
        // Never the person's own folders: the runner's, marked as made for tests.
        config::stand_ins_only();
        FOLDERS.map(|(variable, _)| std::env::var_os(variable).expect("stand-ins checked"))
    })
}

/// The stand-in folder the runner gave for its configuration, as it was at the start.
fn given() -> &'static Path {
    static GIVEN: OnceLock<PathBuf> = OnceLock::new();
    GIVEN.get_or_init(|| {
        let given = PathBuf::from(&runners()[0]);
        // A runner may write `/` after a Windows folder (`…_temp/xdg/config`): one style
        // from the start, as Windows' own folders are.
        if cfg!(windows) { PathBuf::from(given.to_string_lossy().replace('/', "\\")) } else { given }
    })
}

/// Four new, empty folders for one shape, marked as made for tests, set as
/// Sioul's; returns their base, where the shape's other folders go too.
fn blank(name: &str) -> PathBuf {
    let base = given().join(format!("blank-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    // The runner's four again: an earlier shape's folders, which it removed
    // at its end, are no stand-ins any more, and the guard of the tests'
    // folders stops at the first file made while one of them is still set.
    for ((variable, _), runners) in FOLDERS.iter().zip(runners()) {
        // SAFETY: the tests of this file hold ONE_AT_A_TIME, and nothing else runs in this process.
        unsafe { std::env::set_var(variable, runners) };
    }
    for (variable, folder) in FOLDERS {
        config::mark_stand_in(&base.join(folder)).unwrap();
        // SAFETY: the tests of this file hold ONE_AT_A_TIME, and nothing else runs in this process.
        unsafe { std::env::set_var(variable, base.join(folder)) };
    }
    config::stand_ins_only();
    // Blank: Sioul's own folders are not there yet.
    for dir in [config::config_dir(), config::data_dir(), config::state_dir(), config::cache_dir()] {
        assert!(!dir.exists(), "{} is not blank", dir.display());
    }
    base
}

/// A folder as Qt's dialog names it: `/` between its parts, on Windows too.
fn as_qt_says(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// The file's text through the door (sealed or plain): it is there, and reads.
fn there(path: &Path) -> String {
    files::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// One path in one style: on Windows, no `/` in a path Sioul names.
fn one_style(path: &Path) {
    if cfg!(windows) {
        assert!(!path.display().to_string().contains('/'), "{}", path.display());
    }
}

/// Every first step of a blank profile, on `phone`'s folders (none: a
/// computer's), the notes folder already set as the window sets it.
fn first_steps(phone: Option<&config::Phone>, base: &Path) {
    let config_path = config::default_path();
    let config = Config::load(&config_path).unwrap();
    let root = config.places_on(phone).expect("a place for the lists").records;
    one_style(&root);

    // A project: the list read first, as "New project" does (`app::projects::save`), then written.
    let store = sioul_core::projects::ProjectStore::load(&root).unwrap();
    assert!(store.projects.is_empty());
    let id = sioul_core::projects::save_project(&store.file(), "", &sioul_core::projects::ProjectEdit { title: "Taxes".into(), ..Default::default() }).unwrap();
    one_style(&store.file());
    assert!(there(&store.file()).contains("Taxes"));
    assert_eq!(sioul_core::projects::ProjectStore::load(&root).unwrap().get(&id).map(|p| p.title.clone()).as_deref(), Some("Taxes"));

    // The task list new tasks go into (Tasks ▸ ⚙).
    sioul_core::settings::change(&config_path, "tasks.list", None, &SettingValue::Text("local/tasks".into())).unwrap();
    assert_eq!(Config::load(&config_path).unwrap().tasks.list.as_deref(), Some("local/tasks"));

    // A note (Notes ▸ New note).
    let config = Config::load(&config_path).unwrap();
    let notes_root = config.notes_root_path_on(phone).expect("a notes folder");
    let note = sioul_core::notes::create(&notes_root, "", "First note", &sioul_core::notes::new_text("First note", &[], "")).unwrap();
    assert!(there(&notes_root.join(&note)).contains("First note"));

    // A paper with its file (Papers ▸ Add): the file copied into the papers' folder, made at its first use.
    let places = config.places_on(phone).unwrap();
    let scan = base.join("scan.pdf");
    std::fs::write(&scan, b"%PDF-1.7 a stand-in").unwrap();
    let file = sioul_core::papers::Wallet::load_at(&places).unwrap().keep_file(&scan, "passport.pdf").unwrap();
    let paper = sioul_core::papers::Wallet::change_at(&places, |wallet| wallet.put(sioul_core::papers::Paper { title: "Passport".into(), file: file.clone(), ..Default::default() })).unwrap();
    assert!(there(&places.records.join(sioul_core::papers::MANIFEST)).contains("Passport"));
    let wallet = sioul_core::papers::Wallet::load_at(&places).unwrap();
    let kept = wallet.file_path(wallet.get(&paper).unwrap()).unwrap();
    assert_eq!(files::read(&kept).unwrap(), b"%PDF-1.7 a stand-in", "{}", kept.display());

    // A rule (Settings ▸ Rules ▸ New rule).
    let rules = sioul_core::wiring::store::path();
    let rule = sioul_core::wiring::store::Rules::parse(&rules, "version = 1\n\n[[rule]]\nwhen.type = \"message\"\nwhen.event = \"arrives\"\nwhen.if = [{ field = \"subject\", test = \"has-words\", value = [\"avis\"] }]\nthen.type = \"none\"\nthen.action = \"tell\"\n").unwrap().rules.remove(0);
    let made = sioul_core::wiring::store::Rules::change(&rules, |list| list.put(rule, 1_800_000_000)).unwrap().unwrap();
    assert!(there(&rules).contains(&made));
    assert!(sioul_core::wiring::store::Rules::load(&rules).unwrap().get(&made).is_some());

    // A word (Settings ▸ Words): a bill's words, one added to those shipped.
    let shipped = sioul_core::words::compared(&config).shipped.list("payments.bill").to_vec();
    let wanted: Vec<String> = shipped.iter().cloned().chain(["relevé du syndic".to_string()]).collect();
    sioul_core::settings::change(&config_path, "words.payments.bill", None, &SettingValue::Texts(wanted)).unwrap();
    let config = Config::load(&config_path).unwrap();
    assert!(sioul_core::words::compared(&config).yours.list("payments.bill").iter().any(|w| w == "relevé du syndic"));

    // A budget (Money ▸ Budgets ▸ New budget), where the window writes it.
    let ledger = root.join(sioul_core::budget::LEDGER);
    let budget = sioul_core::budget::save_budget(&ledger, "", &sioul_core::budget::BudgetEdit { title: "Home".into(), period: "month".into(), target: 300.0, ..Default::default() }).unwrap();
    assert!(there(&ledger).contains("Home"));
    assert!(sioul_core::budget::Ledger::load(&root).unwrap().budgets.iter().any(|b| b.id == budget));

    // An account, added then switched off (Settings ▸ Accounts).
    let account = config::Account::imap("example", "someone@example.org", "imap.example.org", 993, config::Security::Tls, None);
    config::add_imap_account(&config_path, &account).unwrap();
    config::set_enabled(&config_path, "example", false).unwrap();
    let config = Config::load(&config_path).unwrap();
    assert!(config.accounts.is_empty() && config.accounts_off.iter().any(|a| a.id == "example"));

    // Everything still reads, all together, as the window's next start reads it.
    let config = Config::load(&config_path).unwrap();
    assert_eq!(config.tasks.list.as_deref(), Some("local/tasks"));
    let root = config.places_on(phone).unwrap().records;
    assert_eq!(sioul_core::projects::ProjectStore::load(&root).unwrap().projects.len(), 1);
    assert_eq!(sioul_core::budget::Ledger::load(&root).unwrap().budgets.len(), 1);
    assert_eq!(sioul_core::papers::Wallet::load_at(&config.places_on(phone).unwrap()).unwrap().papers.len(), 1);
}

/// The notes folder as the Notes page's chooser writes it.
fn choose_notes(notes: &str) {
    let config_path = config::default_path();
    assert!(!files::exists(&config_path), "no configuration yet");
    sioul_core::settings::change(&config_path, "case_store", None, &SettingValue::Text(notes.to_string())).unwrap();
    assert_eq!(Config::load(&config_path).unwrap().notes_root.as_deref(), Some(notes));
}

/// The Windows case of a report on 0.0.1: the notes folder chosen in the
/// dialog, there and empty, named with `/` as Qt names it.
#[test]
fn a_blank_profile_with_an_empty_notes_folder() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = blank("empty");
    let notes = base.join("Documents").join("Notes");
    std::fs::create_dir_all(&notes).unwrap();
    choose_notes(&as_qt_says(&notes));
    first_steps(None, &base);
    let _ = std::fs::remove_dir_all(&base);
}

/// A notes folder chosen and missing now (a drive not plugged in): the page
/// says it cannot be read, Projects and Budgets say the folder is not
/// reachable, never "nothing yet", and "New project" never makes it.
#[test]
fn a_chosen_notes_folder_that_is_missing_is_said_never_made() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = blank("missing");
    let notes = base.join("Drive").join("Notes");
    choose_notes(&as_qt_says(&notes));
    let config = Config::load(&config::default_path()).unwrap();
    assert!(matches!(config.notes_folder_on(None), config::NotesFolder::Unreadable(_)));
    let root = config.records_root().unwrap();
    assert!(sioul_core::projects::ProjectStore::load(&root).unwrap_err().contains("not reachable"));
    assert!(sioul_core::budget::Ledger::load(&root).unwrap_err().contains("not reachable"));
    assert!(sioul_core::papers::Wallet::load_at(&config.places().unwrap()).is_err());
    assert!(sioul_core::projects::save_project(&sioul_core::projects::file_in(&root), "", &sioul_core::projects::ProjectEdit { title: "Taxes".into(), ..Default::default() }).is_err());
    assert!(sioul_core::budget::save_budget(&root.join(sioul_core::budget::LEDGER), "", &sioul_core::budget::BudgetEdit { title: "Home".into(), period: "month".into(), target: 1.0, ..Default::default() }).is_err());
    assert!(!base.join("Drive").exists(), "a chosen folder is never made by a write");
    let _ = std::fs::remove_dir_all(&base);
}

/// A phone's folders in a stand-in: its private storage and its shared one.
fn phone_in(base: &Path) -> config::Phone {
    config::Phone { home: base.join("files"), shared: base.join("storage").join("emulated").join("0") }
}

/// A blank phone, through the phone's own path: the window's first start
/// writes its private `Notes` down and keeps its lists out of any notes
/// folder; the Notes page reads it; `Documents/Notes` is offered once, taken
/// only with Android's access, the papers and letters following to
/// `Documents/Papers` and `Documents/Letters` while there are none; the
/// money and client lists stay private whatever the notes folder.
#[test]
fn a_blank_phone_keeps_its_notes_private_until_documents_is_chosen() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = blank("phone");
    let phone = phone_in(&base);
    let (config_path, state) = (config::default_path(), config::state_dir());
    assert_eq!(config::settle_phone_notes(&config_path, &state, &phone).unwrap(), config::Settled::Blank);
    // Written down once, by its whole path: never derived again.
    let config = Config::load(&config_path).unwrap();
    assert_eq!(config.notes_root.as_deref(), Some(phone.private_notes().display().to_string().as_str()));
    assert_eq!(config.notes_folder_on(Some(&phone)), config::NotesFolder::Ready(phone.private_notes().display().to_string()));
    assert_eq!(config::settle_phone_notes(&config_path, &state, &phone).unwrap(), config::Settled::AlreadySet);
    // The lists in the records' folder, private, from the start.
    let places = config.places_on(Some(&phone)).unwrap();
    assert!(places.moved && places.records.starts_with(config::data_dir()));
    assert_eq!(config::documents_offer(&state), config::DocumentsOffer::Open);
    // Documents/Notes only with Android's access.
    assert_eq!(config::notes_to_documents(&config_path, &state, &phone, false), Err(config::DocumentsRefused::NoAccess));
    assert_eq!(Config::load(&config_path).unwrap().notes_root_path_on(Some(&phone)), Some(phone.private_notes()));
    let notes = config::notes_to_documents(&config_path, &state, &phone, true).unwrap();
    assert_eq!(notes, phone.documents_notes());
    assert_eq!(config::documents_offer(&state), config::DocumentsOffer::Taken, "offered once");
    let config = Config::load(&config_path).unwrap();
    assert_eq!(config.notes_folder_on(Some(&phone)), config::NotesFolder::Ready(notes.display().to_string()));
    assert!(phone.is_shared(&notes), "the window says what Android hides while the access is taken back");
    assert_eq!((config.papers_folder_on(Some(&phone)), config.letters_folder_on(Some(&phone))), (phone.documents().join("Papers"), phone.documents().join("Letters")));
    first_steps(Some(&phone), &base);
    // Only notes and papers in Documents; the lists stay private.
    for list in [sioul_core::projects::FILE, sioul_core::budget::LEDGER, sioul_core::papers::MANIFEST] {
        assert!(!phone.documents().join("Notes").join(list).exists(), "{list} stays private");
        assert!(files::exists(config::data_dir().join(sioul_core::storage::RECORDS).join(list)), "{list} in the records' folder");
    }
    assert!(phone.documents().join("Papers").join("passport.pdf").is_file());
    // Back to Sioul's own storage, nothing moved: the papers stay where they were written down.
    assert_eq!(config::notes_to_private(&config_path, &phone).unwrap(), phone.private_notes());
    let config = Config::load(&config_path).unwrap();
    assert_eq!(config.papers_folder_on(Some(&phone)), phone.documents().join("Papers"));
    let _ = std::fs::remove_dir_all(&base);
}

/// A phone from before, its private `Notes` there: written down as it is,
/// never switched, never offered `Documents/Notes` on its page, and refused
/// it while Sioul's lists are in that folder (they stay private).
#[test]
fn an_older_phone_keeps_its_private_notes_folder() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = blank("older-phone");
    let phone = phone_in(&base);
    std::fs::create_dir_all(phone.private_notes()).unwrap();
    std::fs::write(phone.private_notes().join("Groceries.md"), "# Groceries\n").unwrap();
    let (config_path, state) = (config::default_path(), config::state_dir());
    assert_eq!(config::settle_phone_notes(&config_path, &state, &phone).unwrap(), config::Settled::Existing);
    let config = Config::load(&config_path).unwrap();
    assert_eq!(config.notes_root_path_on(Some(&phone)), Some(phone.private_notes()));
    assert!(!config.storage.is_moved(), "nothing moved");
    assert_eq!(config::documents_offer(&state), config::DocumentsOffer::None, "no offer on its page");
    assert_eq!(config::notes_to_documents(&config_path, &state, &phone, true), Err(config::DocumentsRefused::ListsInNotes));
    assert!(!phone.shared.exists(), "nothing made on the shared storage");
    let _ = std::fs::remove_dir_all(&base);
}

/// The same first steps with Sioul's files sealed from the start (docs/store.md):
/// the configuration and the rules go into the store, the notes folder's
/// lists stay plain files.
#[test]
fn a_blank_profile_sealed_from_the_start() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = blank("sealed");
    let store = sioul_core::sealed::Store::create(&sioul_core::sealed::Folders::of_profile(), &sioul_core::sealed::RootKey::generate(), Default::default()).unwrap();
    let mounted = files::mount(std::sync::Arc::new(store));
    let notes = base.join("Documents").join("Notes");
    std::fs::create_dir_all(&notes).unwrap();
    choose_notes(&as_qt_says(&notes));
    first_steps(None, &base);
    assert!(files::is_sealed(&config::default_path()) && !config::default_path().exists(), "the configuration is sealed, never in clear");
    assert!(notes.join(sioul_core::projects::FILE).is_file(), "the notes folder's lists stay plain files");
    drop(mounted);
    let _ = std::fs::remove_dir_all(&base);
}
