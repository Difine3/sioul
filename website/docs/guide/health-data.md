---
description: Health data and a certified host. For a health professional, an appointment or a card that names a patient is health data, and in France whoever keeps it on their servers for you must hold the HDS certification, even when Sioul seals it first. Sioul hosts nothing and cannot be certified itself, since a certification belongs to a host. Your notes, papers and letters are taken as yours and stay plain files that Nextcloud Notes, Obsidian and any file manager open; a client's file, sealed, is the one place for a patient. How to choose a Nextcloud host whose certificate covers it, how to set Sioul up so that everything it sends off your devices goes there, and what stays yours to do.
---

# Health data and a certified host {#health-data}

## In short {#in-short}

For a health professional, an appointment, a contact card or a message that names a patient is health data. In France, whoever keeps it on their servers for you must be certified to host health data (the HDS certification, « hébergeur de données de santé »), and sealing it first changes nothing ([The rule, in France](#the-rule-in-france)).

Sioul is a program on your devices: it hosts nothing, and nothing goes to its developer. A certification belongs to a host, never to a program, so Sioul is not certified and cannot be. What Sioul can do is send everything it keeps off your devices to one place you choose. Two places are open to patients' data:

- **A certified host.** A Nextcloud at a host whose certificate covers it holds your agendas and contacts, the folder between your devices and your notes: everything Sioul sends off your devices, in one place ([Choosing a Nextcloud host](#choosing-a-nextcloud-host), [Setting Sioul up with it](#setting-sioul-up-with-it)).
- **Nobody else.** Your own devices, and a server you own and run yourself ([Without a host](#without-a-host)).

Sioul draws one line through what you keep ([Yours, and your patients'](#yours-and-your-patients)): **your notes, papers and letters are yours**, about you alone, and stay ordinary files that Nextcloud Notes, an Obsidian vault and any file manager open; **a client's file is the one place for a client or a patient**, sealed on your devices and between them.

France is this page's example. Where you work, check the law.

## What counts as health data {#what-counts}

An appointment, a contact or a message that names a patient is health data, wherever it is kept; so is the mere fact of being someone's patient. The GDPR counts « la prestation de services de soins de santé » (art. 4, 15), and the CNIL and the Ordre des médecins say that « la simple connaissance d'une consultation d'un spécialiste peut donner une indication sur l'état de santé » (CNOM-CNIL guide, June 2018, fiche 2). The Court of Justice holds that data revealing health by deduction are health data (*Lindenapotheke*, C-21/23, 4 October 2024).

So in Sioul, for a practice: the agenda that holds your appointments, the address book that holds your patients' cards, the texts and calls your phone receives from them, and your clients' files. Your notes, papers and letters are not meant to be among them ([below](#yours-and-your-patients)).

The people you care for are not your household: for their data you are what the law calls the controller, with its duties (a record of what you keep, telling them, their rights, security). Where you work, check the law.

## Yours, and your patients' {#yours-and-your-patients}

Sioul keeps what you write in two kinds, each treated its own way:

- **Your notes, papers and letters are yours.** Sioul assumes that whatever they hold is about you: your own admin, your life, the running of your practice, never a patient. So they stay ordinary files, readable without Sioul. Your notes are Markdown files in a folder that Nextcloud Notes and an Obsidian vault read and write as Sioul does; your papers and the scans of your letters are PDF files and images in folders of your own, which any file manager opens, on each device and in your Nextcloud's web page ([Plain files on your server](sharing.md#plain-files-on-your-server), [Your admin stays usable without Sioul](without-sioul.md#what-opens-your-data)). The notes and papers on your Nextcloud, kept there as plain files as Sioul now does unless you choose otherwise, are taken as yours in the same way.
- **A client's file is the one place for a client or a patient.** What you keep about someone you work for (their description, your notes on each session, their records, their attachments) goes in their client's file, and nowhere else. <!-- relies: clients-view --> Of what you write, client files alone are sealed wherever they are: on each device's disk and in the folder between your devices, read only by Sioul on your devices ([What travels from this device](sharing.md#what-travels-from-this-device)).

Write a patient's words in their client's file, never in a note, a paper or a letter: the notes Nextcloud Notes or Obsidian read and the papers a file manager opens are open to every program you allow on them, and to whoever runs the server.

## The rule, in France {#the-rule-in-france}

- **Whoever hosts must be certified.** « Toute personne qui héberge des données de santé à caractère personnel recueillies à l'occasion d'activités de prévention, de diagnostic, de soins ou de suivi social et médico-social, pour le compte de personnes physiques ou morales à l'origine de la production ou du recueil de ces données ou pour le compte du patient lui-même réalise cet hébergement dans les conditions prévues au présent article » (Code de la santé publique, art. L. 1111-8, I); that host « est titulaire d'un certificat de conformité » (II).
- **Checking it is yours.** A health professional who confides this hosting to a third party « s'assure que celui-ci est titulaire du certificat de conformité » (art. R. 1111-8-8, II).
- **Hosting is any of six activities**, done for you (art. R. 1111-9): the physical sites, the hardware, the virtual infrastructure, the platform that runs the applications, the administration and operation of the system that holds the data, and their backup, archiving included. A host is certified for the activities it does: a managed Nextcloud needs the last ones on its certificate, not only the data centre.
- **A contract.** « La prestation d'hébergement de données de santé à caractère personnel fait l'objet d'un contrat » (art. L. 1111-8, I).
- **Sealing changes nothing.** « Le chiffrement n'a pas d'impact sur l'obligation de certification. La nature de la donnée de santé à caractère personnel n'est pas modifiée » (Agence du numérique en santé, FAQ updated 21 April 2026). Sioul's sealing protects your patients from a breach; it does not make an uncertified host lawful ([What sealing still does](#what-sealing-still-does)).

Where you work, check the law.

## Choosing a Nextcloud host {#choosing-a-nextcloud-host}

!!! warning "A pointer, not a guarantee"
    What this section says of hosts and of the law is a pointer, as read on the dates given in the sources. Sioul guarantees nothing about any host, its certificate or its contract, and offers and rules change. What holds is what the law, the Agency's list and your contract say on the day you sign: checking them is yours.

Two kinds of offer fit, both at a host certified for what it does for you:

- **A Nextcloud the host runs for you.** It installs Nextcloud, updates it and backs it up; you only sign in. Its certificate must cover running the system and its backups, not only the data centre, and name the service you take. The simplest choice for one practitioner.
- **A certified server on which you run Nextcloud yourself.** The host answers for the building, the machines and what runs them; installing Nextcloud, updating it, watching it and backing it up is your work. Someone you pay to do it for you hosts too, and needs the certification for it.

What does not fit: a Nextcloud at a host that is not certified, wherever its servers are; a Nextcloud that one company runs on another's certified servers, when the first is not certified for running it; a sync app's cloud (Dropbox, Google Drive, OneDrive) carrying Sioul's folder or your notes.

### Before you sign {#before-you-sign}

1. **The list.** The company you sign with is on the Agence du numérique en santé's list of certified hosts, under its own name, for the activities it does for you: for a Nextcloud it runs, the administration and operation, and the backup, among them. A company it relies on for the rest (the data centre, the servers) is on the list too.
2. **The certificate.** Ask for it: it names the activities, the sites and the dates it is valid. Check that it is valid today, and that the service you take is within it.
3. **The contract.** A contract for hosting health data that names that service, signed before a patient's data go there.
4. **Where, and who.** Ask in writing where your data are kept, backups included, and whether a company or a State outside Europe could reach them.
5. **What Sioul needs.** Calendars and contacts (CalDAV and CardDAV) as well as files (WebDAV), and a password that a program on your devices may use, an app password best. Some offers sell calendars and contacts as an option; some start at many users.

Sioul checks none of this for you ([What Sioul will not do for you](#what-sioul-will-not-do-for-you)).

??? note "What some hosts said of themselves, on 3 December 2026"
    What each host says on its own pages, and what a search engine's copy of the Agency's list showed. Sioul has read neither their certificates nor their contracts, and offers change: check the list and ask for the certificate before you sign. Naming a host here is no advice to choose it, and leaving one out says nothing of it.

    | Host | What it offers | Before you sign |
    |---|---|---|
    | Medical Cloud | A Nextcloud it runs, for an independent practitioner as for a larger practice; plans by storage, calendars and contacts as an option. Its servers are in France, at AZNetwork, which says it is certified for the six activities. | That calendars and contacts are in your plan; who signs the hosting contract with you, and whose certificate covers running your Nextcloud. |
    | Axess | A Nextcloud it runs. On the list for the six activities. | That the scope of its certificate names its Nextcloud service. |
    | Aqua Ray | A Nextcloud on its managed private cloud; its offer for health data is its secure private cloud. On the list for the six activities. | That your Nextcloud runs on the offer for health data, in writing. |
    | Leviia (Leviia Next) | A Nextcloud it runs, in OVHcloud's data centres. On the list for activities 3 to 6. | It starts at 100 users: a group practice or a health centre. |
    | TAS France | A partner of Nextcloud, on the list for the six activities. | No current Nextcloud offer was found: ask whether it has one. |
    | OVHcloud | Servers on which you run Nextcloud: a dedicated server or a Public Cloud instance, with its option for health data and a Business or Enterprise support plan. For these, its pages list the site, the machines, the virtual infrastructure, the platform and backups, not running your Nextcloud. | Its certificate in force, since its pages still named an earlier version; that the option is on for each server. |
    | Scaleway | Servers on which you run Nextcloud, in France, under a contract for health data and a Business or Enterprise support plan. Its certificate lists each product with its activities. | The contract, through its sales team; how your backups are covered. |

## Setting Sioul up with it {#setting-sioul-up-with-it}

The aim: every place Sioul sends something off your devices is that one certified Nextcloud. Nextcloud is the one server Sioul reaches for all of it, which is why it is the host to look for.

1. **Your agendas and contacts.** **Accounts ▸ Add an account ▸ Add contacts and calendars**: your Nextcloud's address, your login, its password or an app password made there ([Accounts](accounts.md#add-an-account)). Then Agenda ⚙ ▸ **New events go into** its calendar, and Contacts ⚙ ▸ **New contacts go into** its address book ([The Agenda settings](agenda.md#the-agenda-settings), [The Contacts settings](contacts.md#the-contacts-settings)). An agenda that holds appointments belongs on that account, and nowhere else.
2. **What already names a patient elsewhere** moves there: an event with **Calendar** in its editor ([The Agenda settings](agenda.md#the-agenda-settings)), contacts with **Merge into…** or **Remove…** in Contacts ⚙ ▸ **Address books** ([Address books](contacts.md#address-books)). Check on the new server, then remove the old agenda: Sioul keeps a copy of it first ([Your agendas on their servers](agenda.md#agendas-on-their-servers)). The old server's trash may keep it for a while: empty it there.
3. **The folder between your devices.** **Settings ▸ Sharing ▸ Between your devices**: **Sioul keeps it in step with your Nextcloud itself**, that account, a folder there (`Documents/Sioul`), and your passphrase ([Setting it up](sharing.md#setting-it-up)). A new device joins with **Join your other devices ▸ Sign in to another Nextcloud** ([A new device](sharing.md#a-new-device-through-your-nextclouds-sign-in)). Every part then lands at that host alone, sealed: your clients' files, the texts and calls your phone shares, your drafts and invoices. **No other sync app** (Dropbox, Google Drive, OneDrive, another Nextcloud) may carry Sioul's folder, nor your notes folder.
4. **Notes, papers and letters, yours.** **Settings ▸ Sharing ▸ Notes, papers and letters on your server**: **As plain files on your server**, and **Your server**, the same Nextcloud, so that a slip still lands at a certified host ([Plain files on your server](sharing.md#plain-files-on-your-server)). They stay ordinary files there, for Nextcloud Notes, an Obsidian vault and your file manager. They hold nothing of your patients: each patient's client file is there for that ([Yours, and your patients'](#yours-and-your-patients)).
5. **Mail.** Your mail provider keeps every message on its servers: a mailbox that holds messages naming patients is hosting too. Choose a mail host certified for it, or keep patients out of ordinary mail. To write to a patient by ordinary mail, encrypt it and send the secret apart, by another way (CNIL, référentiel for practices, §10; [Encrypted mail](privacy-security.md#encrypted-mail)). Secure health messaging (MSSanté in France) is reached through software made for it, not Sioul.
6. **Backups.** A backup at a provider is hosting; a backup on a disk you keep is not. Your certified host's own backups count only if its certificate covers them.
7. **AI agents.** What an agent reads goes to the company that runs its model, which takes no part in the care: in **Settings ▸ AI agents**, close **Things in no project** (your agenda, contacts, papers, and your phone's messages and calls among them), and leave the projects that touch patients closed ([Choosing what an agent sees](ai-agent.md#choosing-what-an-agent-sees)). That an agent is a disclosure is Sioul's reading of the secret (CSP art. L. 1110-4), not a ruling.
8. **Your phone.** Sioul on Android reaches the same Nextcloud itself. Another app that reads the same calendars and contacts on your phone (DAVx⁵, the phone's calendar) keeps a copy on your own device: no host, but its notices and widgets may show a patient's name on a locked screen. The CNIL asks to limit what a phone or a tablet holds of health data, and to protect it as your other devices.

Each step is yours to check. Sioul does not know whether a host is certified.

## What a certified host does not change {#what-it-does-not-change}

- **You stay the controller.** The host keeps the data for you; your duties stay yours: the record of what you keep, telling your patients, their rights, the security of your own devices. The CNIL expects of a practice a secret to unlock phones and tablets, a session that locks by itself, a second factor for whoever reads health data, encrypted storage, regular backups (référentiel for practices, §10). Sioul adds no lock of its own: lock your session when you walk away.
- **The host reads what is not sealed.** Your calendars and contacts are ordinary CalDAV and CardDAV on its server, and plain notes are plain files: the host and its administrators can read them, as any server's can. The certification and the contract bind what it may do with them; they do not hide them. That is one more reason to keep patients out of your notes.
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

Your notes, papers and letters stay plain because interoperability is Sioul's ground: they open in Nextcloud Notes, Obsidian and any file manager, with Sioul or without it. That holds only if they hold nothing of anyone else, so a client or a patient has one place, their file, sealed, which only Sioul reads.

Nextcloud is the server for it because it is the one Sioul reaches for everything (calendars, contacts, the sharing folder, plain notes), with no sync app in between, and because it is free software that many hosts run, some of them certified.

??? info "Sources, read on 24 November and 3 December 2026"
    The law and the guides were read on 24 November 2026. On 3 December 2026 neither the Agency's site, Légifrance nor the hosts' sites could be reached from where this page was written: what is marked "a search summary" was read through a search engine's copy.

    - Code de la santé publique, art. L. 1111-8, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000049577902>; art. R. 1111-8-8, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000036656709>; the section that holds art. R. 1111-9, <https://www.legifrance.gouv.fr/codes/section_lc/LEGITEXT000006072665/LEGISCTA000006196138/>; art. L. 1110-4, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000043895798>.
    - Agence du numérique en santé: its FAQ on encrypted data, updated 21 April 2026, through its copy of 13 May 2026 on web.archive.org, <https://web.archive.org/web/20260513131419/https://esante.gouv.fr/faq/si-jheberge-des-donnees-de-sante-chiffrees-suis-je-soumis-lobligation-de-certification-hds>; its list of certified hosts, <https://esante.gouv.fr/offres-services/hds/liste-des-hebergeurs-certifies>, a search summary, 3 December 2026.
    - The GDPR, art. 4 and 34, on the CNIL's site: <https://www.cnil.fr/fr/reglement-europeen-protection-donnees/chapitre1>, <https://www.cnil.fr/fr/reglement-europeen-protection-donnees/chapitre4>.
    - CNOM and CNIL, the practical guide on personal data for doctors, June 2018, <https://www.cnil.fr/sites/cnil/files/atoms/files/guide-cnom-cnil.pdf>; the CNIL's référentiel for medical and paramedical practices, <https://www.cnil.fr/sites/cnil/files/atoms/files/referentiel_-_cabinet.pdf>.
    - Court of Justice of the European Union, *Lindenapotheke*, C-21/23, press release of 4 October 2024, <https://curia.europa.eu/site/upload/docs/application/pdf/2024-10/cp240159en.pdf>.
    - The hosts, 3 December 2026, search summaries: Medical Cloud, <https://www.medicalcloud.fr/nextcloud.html>, <https://medicalcloud.fr/table_fonctions.html>, <https://medicalcloud.fr/politique-confidentialite.html>; AZNetwork, <https://www.aznetwork.eu/hebergeur-de-donnees-de-sante-certifie/>; Axess, <https://www.axess.fr/integration-open-source/integrateur-nextcloud>, <https://www.axess.fr/certificat-hds-axess>; Aqua Ray, <https://www.aquaray.com/en/blog/posts/managed-nextcloud-health-and-sensitive-data>; Leviia, <https://www.leviia.com/en/leviia-next/>, <https://www.leviia.com/en/pricing-leviia-next/>; TAS France, <https://nextcloud.com/blog/nextcloud-is-partnering-up-with-tas-france/>; Scaleway, <https://www.scaleway.com/en/security-and-compliance/hds/>.
    - OVHcloud, its documentation on its certification and on its guarantees, read in its source repository on 3 December 2026: <https://raw.githubusercontent.com/ovh/docs/develop/pages/account_and_service_management/account_information/hds_certification/guide.fr-fr.md>, <https://raw.githubusercontent.com/ovh/docs/develop/pages/account_and_service_management/account_information/hds_garanties/guide.fr-fr.md>.
