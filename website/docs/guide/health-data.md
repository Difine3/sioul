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
- **Checking it is yours.** The controllers who confide this hosting to a third party « s'assurent que celui-ci est titulaire du certificat de conformité » (art. R. 1111-8-8, II).
- **Hosting is any of six activities**, all or some of them done for you (art. R. 1111-9, as rewritten by décret n° 2026-209 of 24 March 2026, in force since 27 March 2026): the physical sites, the hardware, the virtual infrastructure, the platform that runs the applications, « l'administration et l'exploitation du système d'information contenant les données de santé », and « la sauvegarde des données de santé, notamment leur conservation dans le cadre d'un archivage électronique ». A host is certified for the activities it does: for a Nextcloud run for you, look for the administration and operation, and the backup, on a certificate, not only the data centre.
- **Who certifies.** A certification body accredited for it issues the certificate, against a référentiel drawn up by the Agence du numérique en santé and approved by the minister (art. R. 1111-10).
- **A contract.** « La prestation d'hébergement de données de santé à caractère personnel fait l'objet d'un contrat » (art. L. 1111-8, I). Since 26 September 2026 it holds at least fifteen clauses (art. R. 1111-11, I), among them the scope of the host's certificate with its dates, the places where the data are hosted, how access to them is controlled, a ban on using them for anything else, and the return of the data at the end.
- **Through a provider.** When you go through a provider that itself relies on a certified host, your contract with that provider repeats those clauses as they stand in the provider's contract with the host (art. R. 1111-11, II).
- **In Europe.** Since 26 September 2026, health data are stored « exclusivement sur le territoire d'un Etat membre de l'Union européenne ou partie à l'accord sur l'Espace économique européen »; a transfer or a remote access outside it is allowed only under the GDPR's adequacy decisions or appropriate safeguards, which the contract then describes (art. R. 1111-9-1). When the host or one of its subcontractors is subject to a non-European law that could force a transfer or an access, the contract lists those laws, and otherwise says there are none (art. R. 1111-11, I, 15°); the host publishes and keeps up to date a map of its transfers outside Europe, its remote accesses and their risks (art. R. 1111-11, III).
- **Sealing changes nothing.** « Le chiffrement n'a pas d'impact sur l'obligation de certification. La nature de la donnée de santé à caractère personnel n'est pas modifiée » (Agence du numérique en santé, FAQ updated 21 April 2026). Sioul's sealing protects your patients from a breach; it does not make an uncertified host lawful ([What sealing still does](#what-sealing-still-does)).

Where you work, check the law.

## Choosing a Nextcloud host {#choosing-a-nextcloud-host}

!!! warning "A pointer, not a guarantee"
    The hosts named on this page are pointers only, as their own pages and certificates read on 3 December 2026. Sioul guarantees nothing about any of them, their certificates or their contracts, and naming one is no advice to choose it. Certifications, offers and rules change: when you set things up, check them at the source, in the Agency's list of certified hosts, in the host's certificate and in the contract you sign.

Two kinds of offer fit, both at a host certified for what it does for you:

- **A Nextcloud the host runs for you.** It installs Nextcloud, updates it and backs it up; you only sign in. Its certificate must cover running the system and its backups, not only the data centre, and name the service you take. The simplest choice for one practitioner.
- **A certified server on which you run Nextcloud yourself.** The host answers for the building, the machines and what runs them; installing Nextcloud, updating it, watching it and backing it up is your work. Someone you pay to do it for you hosts too, and needs the certification for it.

Some companies sell a Nextcloud that they run on another company's certified servers. The law foresees it: your contract with them repeats the clauses of their contract with the certified host ([The rule, in France](#the-rule-in-france)). Ask which of the two is certified for running your Nextcloud and for its backups, and get it in writing.

What does not fit: a Nextcloud at a host that is not certified, wherever its servers are; a sync app's cloud (Dropbox, Google Drive, OneDrive) carrying Sioul's folder or your notes.

### Before you sign {#before-you-sign}

1. **The list.** The company you sign with is on the Agence du numérique en santé's list of certified hosts, under its own name, for the activities it does for you: for a Nextcloud it runs, the administration and operation, and the backup, among them. A company it relies on for the rest (the data centre, the servers) is on the list too.
2. **The certificate.** Ask for it, or find it on the host's site: it names the référentiel's version, the activities, the sites and the dates it is valid. Check that it is valid today, and that the service you take is within it.
3. **The contract.** A contract for hosting health data that names that service, signed before a patient's data go there, with the clauses the law asks for.
4. **Where, and who.** The contract names where your data are kept, backups included, in Europe, and the non-European laws, if any, that could force the host or its subcontractors to hand them over; the host's map of transfers says the same in public.
5. **What Sioul needs.** Calendars and contacts (CalDAV and CardDAV) as well as files (WebDAV), and a password that a program on your devices may use, an app password best. Some offers sell calendars and contacts as an option, some cap how many devices connect at once, and some start at many users.

Sioul checks none of this for you ([What Sioul will not do for you](#what-sioul-will-not-do-for-you)).

??? note "What some hosts said of themselves, read on 3 December 2026"
    A pointer only, like the rest of this section: what each host's own pages, terms and certificate said on 3 December 2026. The Agency's list was not read for this page, and no contract was. Sioul guarantees nothing about these hosts; check the list, the certificate and the contract yourself before you sign. Leaving a host out says nothing of it.

    | Host | What its pages say | Before you sign |
    |---|---|---|
    | Medical Cloud | A Nextcloud it runs for health professionals, alone or in a practice: plans of up to 10, 100 and 300 GB for 1 to 50 people, a dedicated server above 50; calendar and contacts are options in every plan. Its terms of sale (version of 10 October 2026) name its certified hosts, AZNetwork and Bretagne Telecom (Blue), with servers in France, and keep the maintenance and the security of its service for itself. The certificates on those two hosts' sites: AZNetwork, HDS version 2, the six activities, valid until 6 April 2028; Bretagne Telecom, HDS version 2, valid until 24 February 2028. | That the calendar and contacts options are in your plan; that your contract repeats its hosts' clauses, and which company is certified for running your Nextcloud; its terms allow three devices or sessions at once per account unless you buy more, so count the devices where Sioul will run. |
    | Axess | A Nextcloud it hosts and runs on its own cloud, which it says is certified for health data, or one it installs at your place. The certificate on its site: HDS version 2.0, the six activities, valid from 29 December 2025 to 28 December 2028, for hosting infrastructures and managed services. | That the service you take is within its certificate; what the smallest offer is. |
    | Aqua Ray | A Nextcloud it sets up and runs on its private cloud, in its data centre near Paris. Its pages say it is certified to host health data on its Secure Private Cloud and its Managed Private Cloud. Its certificate was not found on its site. | The certificate, and which offer it covers; that your Nextcloud runs on that offer, in writing. |
    | Leviia (Leviia Next) | A Nextcloud it runs for organisations, with calendars and contacts, from 100 users. Its pages say its services are certified ISO 27001 and HDS, in data centres in France. Its certificate was not read. | The certificate. From 100 users, it fits a group practice or a health centre, not one practitioner. |
    | OVHcloud | Servers on which you run Nextcloud. Its documentation (updated 27 January 2026) lists its dedicated servers and Public Cloud instances as certified, with a Business or Enterprise support plan and its option for health data switched on, in its Control Panel or by asking it. For these, its table of guarantees lists the sites, the hardware, the virtual infrastructure, the platform and backups, not running your Nextcloud. That documentation still names the 2018 version of the référentiel. | Its certificate in force; that the option is on for each server. |
    | Scaleway | Servers on which you run Nextcloud, in its Paris region, under a contract for health data signed with it. Its certificate, in its certification body's public directory (HDS 2024, valid until 27 June 2027), covers its Instances and Block Storage for activities 1 to 4. Its documentation asks you to tag each server for health data and leaves backups to you, within France. | The contract; how your backups are kept, since its certificate names no backup activity. |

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
    The Code de la santé publique was read on Légifrance on 3 December 2026, each article in its version in force that day; the guides and the Court's ruling were read on 24 November 2026. The Agence du numérique en santé's own site could not be read on 3 December 2026: its list of certified hosts was not read for this page.

    - Code de la santé publique on Légifrance, 3 December 2026: art. L. 1111-8 (in force since 1 July 2025), <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000049577902>; art. R. 1111-8-8 (since 1 April 2018), <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000036656709>; art. R. 1111-9 (since 27 March 2026), <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000053720790>; art. R. 1111-9-1 (since 26 September 2026), <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000053720788>; art. R. 1111-10 and the section that holds them, <https://www.legifrance.gouv.fr/codes/section_lc/LEGITEXT000006072665/LEGISCTA000006196138/>; art. R. 1111-11 (since 26 September 2026), <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000053720795>. Art. R. 1111-9, R. 1111-9-1 and R. 1111-11 were rewritten or created by décret n° 2026-209 of 24 March 2026; art. R. 1111-10 dates from 2018. Art. L. 1110-4, <https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000043895798>, read on 24 November 2026.
    - The arrêté of 26 April 2024 that approves the current référentiel of certification, published on 16 May 2024, <https://www.legifrance.gouv.fr/eli/arrete/2024/4/26/TSSD2325104A/jo/texte>, 3 December 2026.
    - Agence du numérique en santé: its FAQ on encrypted data, updated 21 April 2026, read on 24 November 2026 through its copy of 13 May 2026 on web.archive.org, <https://web.archive.org/web/20260513131419/https://esante.gouv.fr/faq/si-jheberge-des-donnees-de-sante-chiffrees-suis-je-soumis-lobligation-de-certification-hds>; the same rule on its G_NIUS guide, 3 December 2026, <https://gnius.esante.gouv.fr/en/regulations/regulation-profiles/healthcare-data-hosting-hds>; its list of certified hosts, not read, <https://esante.gouv.fr/offres-services/hds/liste-des-hebergeurs-certifies>.
    - The GDPR, art. 4 and 34, on the CNIL's site: <https://www.cnil.fr/fr/reglement-europeen-protection-donnees/chapitre1>, <https://www.cnil.fr/fr/reglement-europeen-protection-donnees/chapitre4>.
    - CNOM and CNIL, the practical guide on personal data for doctors, June 2018, <https://www.cnil.fr/sites/cnil/files/atoms/files/guide-cnom-cnil.pdf>; the CNIL's référentiel for medical and paramedical practices, <https://www.cnil.fr/sites/cnil/files/atoms/files/referentiel_-_cabinet.pdf>.
    - Court of Justice of the European Union, *Lindenapotheke*, C-21/23, press release of 4 October 2024, <https://curia.europa.eu/site/upload/docs/application/pdf/2024-10/cp240159en.pdf>.
    - The hosts, read on 3 December 2026. Medical Cloud: its Nextcloud page, <https://www.medicalcloud.fr/nextcloud.html>; its prices, <https://www.medicalcloud.fr/tarifs.html>; its table of features, <https://medicalcloud.fr/table_fonctions.html>; its terms of sale, <https://www.medicalcloud.fr/cgv.html>; its legal notice, <https://www.medicalcloud.fr/mentions-legales.html>. AZNetwork: <https://www.aznetwork.eu/hebergeur-de-donnees-de-sante-certifie/>, its guarantees, <https://www.aznetwork.eu/hebergeur-de-donnees-de-sante-certifie/garanties-hds/>, its certificate, <https://www.aznetwork.eu/wp-content/uploads/2026/03/AZNETWORK-Certificat-HDS-Aznetwork-2026-2028.pdf>. Bretagne Telecom: its certificate, <https://www.bt-blue.com/wp-content/uploads/2026/03/Certificate-BRETAGNE-TELECOM-HDS.pdf>. Axess: <https://www.axess.fr/integration-open-source/integrateur-nextcloud>, <https://www.axess.fr/certifications>, its certificate, <https://www.axess.fr/sites/default/files/medias/files/2026/02/certificat_LNE_38759-3_sign.pdf>. Aqua Ray: <https://www.aquaray.com/en/blog/posts/managed-nextcloud-health-and-sensitive-data>, <https://www.aquaray.com/en/blog/posts/aqua-ray-private-secure-cloud>. Leviia: <https://www.leviia.com/en/leviia-next/>, <https://www.leviia.com/en/pricing-leviia-next/>. OVHcloud: <https://www.ovhcloud.com/fr/compliance/hds/>, and its documentation in its source repository, <https://raw.githubusercontent.com/ovh/docs/develop/pages/account_and_service_management/account_information/hds_certification/guide.fr-fr.md>, <https://raw.githubusercontent.com/ovh/docs/develop/pages/account_and_service_management/account_information/hds_garanties/guide.fr-fr.md>. Scaleway: its certificate in BSI's directory, <https://www.bsigroup.com/en-GB/products-and-services/assessment-and-certification/validation-and-verification/client-directory-certificate/HDS%20809731>, and its documentation in its source repository, <https://github.com/scaleway/docs-content/blob/main/pages/instances/reference-content/instances-shared-responsibility-model.mdx>, <https://github.com/scaleway/docs-content/blob/main/pages/instances/how-to/tag-instances-hds.mdx>.
