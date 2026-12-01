// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! `sioul rules`: older settings into rules of the list (docs/rules.md,
//! "Older settings into rules"; `sioul_core::wiring::migrate`). `migrate
//! --dry-run` says what each older setting becomes, in the editor's words,
//! and what stays where it is and why, writing nothing; `migrate` does it,
//! one change of the list (the window's Settings ▸ Rules offers its Undo).

use crate::Session;
use clap::Subcommand;
use sioul_core::wiring::migrate;

#[derive(Subcommand)]
pub(crate) enum RulesCommand {
    /// Older settings (projects' routes and their tasks, topics' senders, rules
    /// an older Sioul saved) become rules of the list, each doing what it did;
    /// what cannot stays where it is, said why. Nothing changes with --dry-run.
    Migrate {
        #[arg(long)]
        dry_run: bool,
    },
}

pub(crate) fn run(s: &Session, command: RulesCommand) -> Result<(), String> {
    let RulesCommand::Migrate { dry_run } = command;
    let plan = migrate::plan_here(&s.config, &s.tr)?;
    if plan.count() == 0 && plan.stays.is_empty() {
        println!("{}", s.tr.text("rules-migrate-nothing", None));
        return Ok(());
    }
    if !plan.becomes.is_empty() {
        println!("{}", s.tr.text("rules-migrate-becomes", None));
        for change in &plan.becomes {
            println!("  • {}", crate::plain_lines(&change.sentence));
        }
    }
    if !plan.stays.is_empty() {
        println!("{}", s.tr.text("rules-migrate-stays", None));
        for change in &plan.stays {
            println!("  • {}", crate::plain_lines(&change.sentence));
            println!("    {}", crate::plain_lines(&change.why));
        }
    }
    if dry_run || plan.count() == 0 {
        return Ok(());
    }
    let now = sioul_core::zone::now().timestamp().as_second();
    let applied = migrate::convert_here(&s.config, &s.tr, now)?;
    println!("{}", s.tr.text("rules-migrate-done", Some(&s.tr.counted(applied.count()))));
    Ok(())
}
