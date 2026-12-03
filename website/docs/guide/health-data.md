---
description: Health data and a certified host. For a health professional, an appointment, a card or a note that names a patient is health data, and in France whoever keeps it on their servers for you must hold the HDS certification, even when Sioul seals it first. Sioul hosts nothing and cannot be certified itself, since a certification belongs to a host. How to choose a Nextcloud host whose certificate covers it, how to set Sioul up so that everything it sends off your devices goes there, and what stays yours to do.
---

# Health data and a certified host {#health-data}

## In short {#in-short}

For a health professional, an appointment, a contact card, a message or a note that names a patient is health data. In France, whoever keeps it on their servers for you must be certified to host health data (the HDS certification, « hébergeur de données de santé »), and sealing it first changes nothing ([The rule, in France](#the-rule-in-france)).

Sioul is a program on your devices: it hosts nothing, and nothing goes to its developer. A certification belongs to a host, never to a program, so Sioul is not certified and cannot be. What Sioul can do is send everything it keeps off your devices to one place you choose. Two places are open to patients' data:

- **A certified host.** A Nextcloud at a host whose certificate covers it holds your agendas and contacts, the folder between your devices and your notes: everything Sioul sends off your devices, in one place ([Choosing a Nextcloud host](#choosing-a-nextcloud-host), [Setting Sioul up with it](#setting-sioul-up-with-it)).
- **Nobody else.** Your own devices, and a server you own and run yourself ([Without a host](#without-a-host)).

France is this page's example. Where you work, check the law.

## What counts as health data {#what-counts}

An appointment, a contact or a message that names a patient is health data, wherever it is kept; so is the mere fact of being someone's patient. The GDPR counts « la prestation de services de soins de santé » (art. 4, 15), and the CNIL and the Ordre des médecins say that « la simple connaissance d'une consultation d'un spécialiste peut donner une indication sur l'état de santé » (CNOM-CNIL guide, June 2018, fiche 2). The Court of Justice holds that data revealing health by deduction are health data (*Lindenapotheke*, C-21/23, 4 October 2024).

So in Sioul, for a practice: the agenda that holds your appointments, the address book that holds your patients' cards, the texts and calls your phone receives from them, your clients' files, and any note or letter that names one of them.

The people you care for are not your household: for their data you are what the law calls the controller, with its duties (a record of what you keep, telling them, their rights, security). Where you work, check the law.

## The rule, in France {#the-rule-in-france}

- **Whoever hosts must be certified.** « Toute personne qui héberge des données de santé à caractère personnel recueillies à l'occasion d'activités de prévention, de diagnostic, de soins ou de suivi social et médico-social, pour le compte de personnes physiques ou morales à l'origine de la production ou du recueil de ces données ou pour le compte du patient lui-même réalise cet hébergement dans les conditions prévues au présent article » (Code de la santé publique, art. L. 1111-8, I); that host « est titulaire d'un certificat de conformité » (II).
- **Checking it is yours.** A health professional who confides this hosting to a third party « s'assure que celui-ci est titulaire du certificat de conformité » (art. R. 1111-8-8, II).
- **Hosting is any of six activities**, done for you (art. R. 1111-9): the physical sites, the hardware, the virtual infrastructure, the platform that runs the applications, the administration and operation of the system that holds the data, and their backup, archiving included. A host is certified for the activities it does: a managed Nextcloud needs the last ones on its certificate, not only the data centre.
- **A contract.** « La prestation d'hébergement de données de santé à caractère personnel fait l'objet d'un contrat » (art. L. 1111-8, I).
- **Sealing changes nothing.** « Le chiffrement n'a pas d'impact sur l'obligation de certification. La nature de la donnée de santé à caractère personnel n'est pas modifiée » (Agence du numérique en santé, FAQ updated 21 April 2026). Sioul's sealing protects your patients from a breach; it does not make an uncertified host lawful ([What sealing still does](#what-sealing-still-does)).

<!-- hds-v2 -->

Where you work, check the law.

## Choosing a Nextcloud host {#choosing-a-nextcloud-host}

<!-- hosts -->

## Setting Sioul up with it {#setting-sioul-up-with-it}

The aim: every place Sioul sends something off your devices is that one certified Nextcloud. Nextcloud is the one server Sioul reaches for all of it, which is why it is the host to look for.

1. **Your agendas and contacts.** **Accounts ▸ Add an account ▸ Add contacts and calendars**: your Nextcloud's address, your login, its password or an app password made there ([Accounts](accounts.md#add-an-account)). Then Agenda ⚙ ▸ **New events go into** its calendar, and Contacts ⚙ ▸ **New contacts go into** its address book ([The Agenda settings](agenda.md#the-agenda-settings), [The Contacts settings](contacts.md#the-contacts-settings)). An agenda that holds appointments belongs on that account, and nowhere else.
2. **What already names a patient elsewhere** moves there: an event with **Calendar** in its editor ([The Agenda settings](agenda.md#the-agenda-settings)), contacts with **Merge into…** or **Remove…** in Contacts ⚙ ▸ **Address books** ([Address books](contacts.md#address-books)). Check on the new server, then remove the old agenda: Sioul keeps a copy of it first ([Your agendas on their servers](agenda.md#agendas-on-their-servers)). The old server's trash may keep it for a while: empty it there.
3. **The folder between your devices.** **Settings ▸ Sharing ▸ Between your devices**: **Sioul keeps it in step with your Nextcloud itself**, that account, a folder there (`Documents/Sioul`), and your passphrase ([Setting it up](sharing.md#setting-it-up)). A new device joins with **Join your other devices ▸ Sign in to another Nextcloud** ([A new device](sharing.md#a-new-device-through-your-nextclouds-sign-in)). Every part then lands at that host alone, sealed: your clients' files, the texts and calls your phone shares, your drafts and invoices. **No other sync app** (Dropbox, Google Drive, OneDrive, another Nextcloud) may carry Sioul's folder, nor your notes folder.
4. **Notes, papers and letters.** **Settings ▸ Sharing ▸ Notes, papers and letters on your server**, **Your server**: the same Nextcloud ([Plain files on your server](sharing.md#plain-files-on-your-server)). As plain files, the host keeps them readable, as it is certified to; sealed, only your devices read them. Either way, keep a patient's words in their client's file, and your notes about you alone.
5. **Mail.** Your mail provider keeps every message on its servers: a mailbox that holds messages naming patients is hosting too. Choose a mail host certified for it, or keep patients out of ordinary mail. To write to a patient by ordinary mail, encrypt it and send the secret apart, by another way (CNIL, référentiel for practices, §10; [Encrypted mail](privacy-security.md#encrypted-mail)). Secure health messaging (MSSanté in France) is reached through software made for it, not Sioul.
6. **Backups.** A backup at a provider is hosting; a backup on a disk you keep is not. Your certified host's own backups count only if its certificate covers them.
7. **AI agents.** What an agent reads goes to the company that runs its model, which takes no part in the care: in **Settings ▸ AI agents**, close **Things in no project** (your agenda, contacts, papers, and your phone's messages and calls among them), and leave the projects that touch patients closed ([Choosing what an agent sees](ai-agent.md#choosing-what-an-agent-sees)). That an agent is a disclosure is Sioul's reading of the secret (CSP art. L. 1110-4), not a ruling.
8. **Your phone.** Sioul on Android reaches the same Nextcloud itself. Another app that reads the same calendars and contacts on your phone (DAVx⁵, the phone's calendar) keeps a copy on your own device: no host, but its notices and widgets may show a patient's name on a locked screen. The CNIL asks to limit what a phone or a tablet holds of health data, and to protect it as your other devices.

Each step is yours to check. Sioul does not know whether a host is certified.

## What a certified host does not change {#what-it-does-not-change}

- **You stay the controller.** The host keeps the data for you; your duties stay yours: the record of what you keep, telling your patients, their rights, the security of your own devices. The CNIL expects of a practice a secret to unlock phones and tablets, a session that locks by itself, a second factor for whoever reads health data, encrypted storage, regular backups (référentiel for practices, §10). Sioul adds no lock of its own: lock your session when you walk away.
- **The host reads what is not sealed.** Your calendars and contacts are ordinary CalDAV and CardDAV on its server, and plain notes are plain files: the host and its administrators can read them, as any server's can. The certification and the contract bind what it may do with them; they do not hide them.
- **Who you share with sees what you share.** An agenda shared with a secretary or a colleague shows them its titles; a read-only link shows them to whoever has it.

### What sealing still does {#what-sealing-still-does}

Sealed, a breach of your devices' files or of the sharing folder does not reveal your patients: the GDPR spares telling each person of a breach when the data are unintelligible to whoever reads them (art. 34, 3, a). The folder's host sees how many files, their sizes and when they change, never a name or a word ([What it protects](sharing.md#what-it-protects-and-what-it-cannot-hide)).

## Without a host {#without-a-host}

- **A server you own and run yourself**, at home or at your practice, keeps your patients' data with no one else. A server you rent, a managed Nextcloud, a machine in someone's data centre or a backup at a provider puts them with a host: where you work, the law may ask that host to be certified for health data, even when the data are sealed (in France, CSP art. L. 1111-8). Keep your server updated, reached only through your own connection, and backed up to a disk you keep.
- **Your own devices only**: your patients' data kept on them are confided to no one, and no certification is asked. Sioul's sharing between your devices then goes through Syncthing, or a server of your own, never a provider.

Where you work, check the law.

## What Sioul will not do for you {#what-sioul-will-not-do-for-you}

- **Be certified.** A program cannot be: the certificate is your host's.
- **Check your host.** Sioul does not read the list of certified hosts, nor your contract.
- **Replace a practice's software.** Sioul holds no patient identity (INS), no secure health messaging, no link to the health insurance; a profession that needs these keeps its professional software for them.
- **Connect to Doctolib.** You open it as a site in Sioul; its data stay at Doctolib, which is certified to host them ([Sites](sites.md)).

## Why it works this way {#why-it-works-this-way}

Sioul seals what it keeps on your devices and what travels between them, so that a lost laptop, a stolen phone or a curious provider reveals nothing. The law asks something else: that whoever keeps health data for a professional answers for it, certified and under contract. One does not replace the other, so Sioul does both where it can and says plainly where it cannot: it seals, and it lets you put every server it uses at a host that answers for them.

Nextcloud is the server for it because it is the one Sioul reaches for everything (calendars, contacts, the sharing folder, plain notes), with no sync app in between, and because it is free software that many hosts run, some of them certified.

??? info "Sources, read on 24 November and 3 December 2026"
    <!-- sources -->
