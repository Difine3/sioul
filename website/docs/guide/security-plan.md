---
description: A security plan you can live with. Why Sioul asks for strong locks at all, so that letters can come back to mail, secured; how to keep getting in apart from getting back, in three independent layers (what you know, your vault with security keys, a recovery kit on paper in two places); where each of Sioul's own parts sits in that plan; what to do, in order, when a security key is lost, the master password is forgotten or every device is gone; and the habits that keep the plan working.
---

# A security plan you can live with {#security-plan}

## In short {#in-short}

Sioul encrypts mail, works with security keys and opens your password manager for one reason: so that the letters of banks, insurers and public offices can come back to your mailbox, secured, instead of being scattered across one portal per office ([why](privacy-security.md#why-sioul-encrypts-mail)). Strong locks bring their own fear: the fear of locking yourself out.

This page is a plan against that fear, made for a tired person. You learn one password. Everything else is written down once, kept in two places, and left alone until the day you need it. The plan separates **getting in**, which you do every day, from **getting back**, which you may never do, so that losing one thing never costs you everything.

## Why strong locks at all {#why-strong-locks}

Mail was not built to be private, and organisations answered by building their own "secure mailboxes": each with its login and its code, each a store of millions of people's data, several of which have been breached since 2020 ([the record, each breach with its notice](privacy-security.md#why-sioul-encrypts-mail)). A letter encrypted to a key you hold can sit on any server without being readable, and then it can come back to your own mailbox. For that, your keys and your logins need locks strong enough to trust, and a way back that does not depend on luck.

## Getting in is not getting back {#getting-in-is-not-getting-back}

The common trap is a circle. Your security keys open your password manager, and the password manager holds the PINs of your security keys. Your mail account's password is in the password manager, and the password manager sends its codes to your mail. Each lock is strong, and one lost key or one forgotten password closes the whole circle at once.

The way out of the circle is to give each important account a way back that needs no other account and no security key: a code or a phrase on paper. The locks you use every day stay strong; the way back simply goes around them.

## Three layers {#three-layers}

**1. What you know.** One password, the master password of your password manager, learned by heart. A second one if you share between devices: Sioul's sharing passphrase. Nothing else needs to live in your memory.

**2. Your vault and your security keys.** The password manager holds every other password, and the PINs of your security keys. Two security keys, registered on every account that takes them, are your second step each day: a security key answers only the site it was registered for, so a fake page cannot fool it. One stays on your key ring, the other at home.

**3. A recovery kit, on paper.** The codes and phrases that bring each account back without the two other layers. It is printed or written by hand, kept in two copies in two places (one of them away from home, or in a fire-resistant box), and it opens without any account, any device or any key. A copy on a USB stick is fine too, if it is encrypted with a password that is not kept in your password manager.

What goes into the kit:

| For | What to write |
|---|---|
| Your password manager | its account's e-mail address and its server; its recovery code for two-step login |
| Your mail account | its address; the backup codes of its two-step login; its recovery phrase or recovery file, if your provider offers one |
| Each security key | a name you wrote on it; its FIDO2 PIN; its OpenPGP PIN, Admin PIN and Reset Code |
| Sioul, on each computer | the recovery code of what Sioul keeps there ([below](#the-sealed-store-on-a-computer)) |
| Sioul's sharing | its passphrase |
| Your encrypted mail | where the offline copy of your OpenPGP key is, and the passphrase that opens it; the key's revocation certificate |
| Your master password | your choice: see [Habits](#habits) |

## Where Sioul's own parts sit {#where-sioul-s-parts-sit}

### The sealed store on a computer {#the-sealed-store-on-a-computer}

On a computer, what Sioul keeps is sealed on the disk under a key that your system's keyring holds, and your session opens it ([Your data stays yours](privacy-security.md#what-stays-on-your-computer)). The keyring belongs to layer 1: your session's password opens it. If the keyring ever loses that key (a reinstalled system, a keyring reset), a **way back** opens what Sioul keeps again. In **Settings ▸ Devices**, this device's card, under its **Details**, the card **What Sioul keeps here** lets you keep any of three, each optional:

- **A passphrase**, at least 12 characters, your sharing's if you like. It stays the passphrase of the day you kept it, even if your sharing's changes later.
- **A recovery code**, 52 letters and digits in groups of four, shown once. It goes into the kit. A new code replaces the one before: write the new one in the kit, and strike out the old one.
- **Your security key**, with its PIN: each security key Sioul knows on that computer that can decrypt. A key that was reset or given a new encryption key no longer opens it, and the card says so.

Whoever holds the computer's disk and one of these ways back can open what Sioul keeps there, which is why the kit stays away from the computer.

With no way back at all, Sioul can still **Start again from your servers and your other devices**: your mail, agendas and contacts come back from their servers, and what your sharing carries comes back from your other devices. What was sealed is set aside whole, never removed, so that a way back found later still opens it.

On phones and tablets, Sioul seals its files only when you choose it ([On a phone](privacy-security.md#on-a-phone)). A way back can be kept on a sealed phone's card, but a phone does not ask for one at its start yet: if Android ever lost the key (the app's data moved to another phone, which never takes Android's keys along), what was sealed there stays closed. The card What Sioul keeps here (Settings ▸ Devices, this phone's card, under its Details) then says so and offers **Start again from your servers and your other devices**: what was sealed is set aside, never removed, Sioul opens again empty, and your mail, agendas, contacts and what your sharing carries come back once the phone joins your sharing again with its passphrase.

### The sharing's passphrase {#the-sharing-s-passphrase}

What travels between your devices is sealed with a key made from your sharing's passphrase ([Sharing between your devices](sharing.md#what-it-protects-and-what-it-cannot-hide)). It is kept nowhere and sent nowhere, so nobody can find it again for you. Lost, it costs a new sharing folder, never your data: each device keeps its own copy. It belongs in the kit because, the day every device is gone, it is what lets a new one join the others' folder.

The sharing folder passes changes between your devices; it is not a backup on its own ([Between your devices](without-sioul.md#between-your-devices)). Keep at least one device, or a backup of one computer's Sioul folders.

### Your password manager in Sioul {#your-password-manager-in-sioul}

Sioul opens your Bitwarden vault itself, read only, and never keeps your master password ([Your password manager](accounts.md#your-password-manager)). On a computer, the vault opens with your security key as the second step, or with the security key alone when Bitwarden knows it as a passkey used for encryption; on a phone, with the master password and a code. Each device keeps your accounts' passwords in its own keyring, so a locked or forgotten vault never stops your mail from arriving on a device already set up.

### Security keys {#security-keys}

One FIDO2 security key serves three purposes in Sioul:

- **Sites**: a site that asks for it gets it, with its PIN asked in Sioul's own dialog ([Security keys](sites.md#security-keys)).
- **Your vault**: as Bitwarden's second step, or as a passkey (above).
- **Encrypted mail**: the key's OpenPGP part signs and opens your mail, and its private keys never leave it ([Security key](accounts.md#security-key)).

FIDO2 and OpenPGP are separate parts of the key, each with its own PIN. Sioul only uses the key: it never asks for the Admin PIN, never changes or unblocks a PIN, and never loads or makes keys on it.

### Encrypted mail and its key {#encrypted-mail-and-its-key}

An OpenPGP key is the one thing in this plan that cannot be made again: mail encrypted to a lost key stays closed. Sioul never shares your own secret keys between devices ([Encryption](accounts.md#encryption)). So the key that matters is best made outside the security key, with GnuPG, copied once to an offline place, then loaded onto your security keys or brought into Sioul with **Import a key…**. A key made on the security key itself cannot be copied, and a key made in Sioul cannot yet be handed to you as a copy for the kit (not built yet). For a key made in Sioul, **Save the revocation certificate** gives the paper that says, if it is ever lost or stolen, that the key must no longer be used.

### Health data {#health-data}

For a health professional, the plan adds a host: whoever keeps your patients' data on their servers must, in France, be certified for it, and sealing changes nothing to that rule. [Health data and a certified host](health-data.md) says how to choose one and how to point every server Sioul uses at it. Your recovery kit then covers that host's account as well: its address, its two-step login's backup codes.

## When something is lost {#when-something-is-lost}

Read these once, on a calm day. On the bad day, follow them in order and do nothing else first.

### A security key lost {#a-security-key-lost}

1. **Nothing is urgent.** Your other key opens everything, since both were registered. Whoever finds the lost one needs its PIN: a YubiKey's FIDO2 part locks itself after eight wrong PINs in a row, and an OpenPGP card's PIN, by default, after three.
2. **Take the lost key off each account** where it was registered: your password manager, your mail account, your sites. Your kit's list says where.
3. **Your encrypted mail.** If your OpenPGP key was made outside and loaded onto both security keys, nothing is lost. If the lost key held the only copy, the mail encrypted to it can no longer be opened: make a new key and revoke the old one with its revocation certificate (with GnuPG: Sioul cannot revoke a key yet).
4. **With only one key, now lost**: open your password manager with its recovery code from the kit. Bitwarden then turns off every second step of the account and makes a new recovery code: set a new security key as your second step at once, and write the new code in the kit.
5. **Buy a replacement**, register it everywhere, and write its PINs in the vault and the kit.

What Sioul keeps on a computer is not touched: the keyring still opens it. A security key's way back needs that key and its PIN, so with the key gone, your recovery code remains the way back.

### The master password forgotten {#the-master-password-forgotten}

1. **Nothing stops at once.** Each device keeps your accounts' passwords in its own keyring: your mail keeps arriving, and Sioul needs the vault only to fill a site or to take a password for a new account.
2. **Look for a way in that needs no master password.** Bitwarden cannot recover or reset it, and says so. What remains: a device where your vault is still open; a security key that Bitwarden knows as a passkey used for encryption (it opens the vault in Sioul on a computer too); emergency access, if you set it up with someone you trust beforehand; the hint you set.
3. **Export your vault** from wherever it still opens, before anything else.
4. **If nothing opens it**, the account must be deleted and made again: your passwords then come back one service at a time, through each one's "forgot password" link, which writes to your mail. This is why your mail account has a way back of its own in the kit.

### Every device lost {#every-device-lost}

A fire, a theft, a move gone wrong: your computers and phones are gone, your security keys and your kit remain.

1. **Your password manager**, on a new device: its master password, then a security key, or the recovery code from the kit. Without a second step on the account, Bitwarden sends a code to your mail when you log in from an unknown device: reach your mail first in that case (step 2).
2. **Your mail**: its password from the vault, or its own way back from the kit.
3. **Install Sioul** and join your sharing with its passphrase ([Setting it up](sharing.md#setting-it-up)). What the sharing carries comes back from the folder; your mail, agendas and contacts come back from their servers; each account asks its password once, which your vault gives.
4. **A backup of a computer's Sioul folders**, if you kept one: put it back. Sealed, it opens only with a way back: the new computer's keyring holds no key for it, so Sioul asks for one, and the recovery code from the kit opens it.
5. **Encrypted mail**: plug in your security key and choose **Use a security key** in Accounts. A key that lived only on a lost computer is gone with it, unless its offline copy is in the kit.
6. **Your phone**: install Sioul and join the sharing the same way.

### A keyring lost on one computer {#a-keyring-lost}

A reinstalled system or a reset keyring loses the key that opens what Sioul keeps there. Sioul says so before its window opens and offers your ways back: the passphrase you kept, the recovery code, your security key with its PIN. Without any, **Start again from your servers and your other devices** sets the sealed files aside and starts again. Your OpenPGP key made in Sioul on that computer comes back with a way back: Sioul keeps a copy of its passphrase beside the key, sealed with everything else, so the store's way back opens it too. With **Start again** it is lost, since the key itself is among the files set aside.

## Habits that keep it working {#habits}

- **Register two security keys everywhere.** One lost key is then an errand, not a lockout.
- **Give each security key its own PINs.** A YubiKey's OpenPGP part comes with the PIN 123456 and the Admin PIN 12345678, which Yubico says to change: defaults are public.
- **Keep recovery codes out of the vault.** A vault cannot hold the key to itself: Bitwarden asks you to keep its recovery code outside, and suggests a printed copy.
- **Keep the kit in two places.** A fire, a flood or a burglary takes one place, rarely two.
- **Update the kit when a code changes.** Bitwarden's recovery code changes after each use, and a new recovery code in Sioul replaces the one before. A stale code is worse than none, because you trust it.
- **Keep your mail's way back off its own services.** A provider whose cloud you cannot open once locked out is the wrong place for its recovery phrase; Proton says as much of its own.
- **Make the OpenPGP key that matters outside the security key**, and keep its copy offline, as Yubico's guide does before importing a key. A key made on the card cannot be copied.
- **Keep one backup of a computer's Sioul folders.** Sealed, it is safe on any disk or cloud; the sharing folder is not a backup.
- **Turn on your system's disk encryption, and lock your session when you walk away.** What Sioul keeps opens with your session; nothing in Sioul locks beyond it ([Your data stays yours](privacy-security.md#what-stays-on-your-computer)).
- **Read the kit once a year**, on a calm day. Check that each code is still the current one where the service shows it (Bitwarden shows its recovery code in its settings). A plan never looked at drifts away from your accounts.
- **Keep the master password the only thing you learn.** Every other secret is written somewhere; the plan works because memory is asked so little.

**Your master password and the kit.** If you fear forgetting it (an illness, a long break), write it in one copy of the kit, the one in the place you trust most. Whoever finds that copy holds your vault, so the other copy stays without it.

## Not built yet {#not-built-yet}

- **A copy of an OpenPGP key made in Sioul**, for the kit. Until then, make the key that matters with GnuPG and import it.
- **Revoking an OpenPGP key** from Sioul: GnuPG does it.
- **A way back used at a phone's or a tablet's start**: one can be kept there, but the screen that asks for it runs on computers only.
- **The root key kept in the sharing folder itself**, as one more way back.
- **Your security key for your vault on Android**: the vault opens there with the master password and a code.
- **A kit gathered by Sioul**: you write it yourself, from this page.
- **Some of this is not yet tried on real hardware**: security keys inside sites and for your Bitwarden vault ([What Sioul cannot protect](privacy-security.md#what-sioul-cannot-protect)).

## Why it works this way {#why-it-works-this-way}

A lock that only works while you remember everything fails exactly when you are ill, exhausted or grieving. The W3C names remembered passwords and copied codes as barriers for people whose memory or executive function is impaired, and password managers as a remedy (WCAG 2.2, criterion 3.3.8). So this plan asks your memory for one password, puts the rest in a vault for daily use, and on paper for the day the vault itself is out of reach. Paper fails in other ways than devices: it needs no battery, no account and no key, and a fire in one place leaves the other copy.

Separating getting in from getting back lets each be as strong as it should. Daily locks can be strict, a security key that no fake page fools, because the way back does not go through them. The way back can be simple, a code on paper, because it is kept where only you go.

??? info "Sources"
    Read on 3 December 2026.

    - Bitwarden, "Recovery codes": what the recovery code does (it turns off every two-step login method, then a new one is made), where it is shown, the advice of a printed copy, and the code sent to your mail from an unknown device without a second step: <https://bitwarden.com/help/two-step-recovery-code/>.
    - Bitwarden, "Lost two-step login device": <https://bitwarden.com/help/lost-two-step-device/>.
    - Bitwarden, "Forgot master password": Bitwarden cannot access, retrieve or reset it; the hint, emergency access, a known device or a passkey: <https://bitwarden.com/help/forgot-master-password/>.
    - Bitwarden, "Log in with passkeys": a passkey used for vault encryption decrypts the vault; passkeys bypass two-step login: <https://bitwarden.com/help/login-with-passkeys/>.
    - Proton, "How to use a recovery phrase": twelve words that reset the password and recover the account's data; not to be kept in Proton's own services: <https://proton.me/support/recovery-phrase>.
    - Yubico, YubiKey technical manual, "FIDO specifics": eight wrong PINs in succession lock the FIDO2 application; a reset destroys its credentials: <https://docs.yubico.com/hardware/yubikey/yk-tech-manual/yk5-apps-fido.html>.
    - Yubico Authenticator guide, "Factory reset": one application's reset leaves the others alone; what a FIDO2 reset removes: <https://docs.yubico.com/software/yubikey/tools/authenticator/auth-guide/reset.html>.
    - Yubico, "What is PGP?" and the technical manual's OpenPGP page: the default PIN 123456 and Admin PIN 12345678, to be changed: <https://developers.yubico.com/PGP/>, <https://docs.yubico.com/hardware/yubikey/yk-tech-manual/yk5-apps-openpgp.html>.
    - Yubico, ykman's OpenPGP commands: the Reset Code or the Admin PIN unblocks the PIN; a reset wipes all OpenPGP data: <https://docs.yubico.com/software/yubikey/tools/ykman/OpenPGP_Commands.html>.
    - Yubico, "Importing keys": a backup of the key, kept offline, before it goes onto the card: <https://developers.yubico.com/PGP/Importing_keys.html>.
    - GnuPG, "The GnuPG Smartcard HOWTO": three wrong PINs in a row block an OpenPGP card's PIN: <https://www.gnupg.org/howtos/card-howto/en/ch03s02.html>.
    - W3C, WCAG 2.2, success criterion 3.3.8: <https://www.w3.org/TR/WCAG22/#accessible-authentication-minimum>.
    - The breaches of organisations' stores and the advice of ANSSI, the CNIL and NIST, each with its source: [Why Sioul encrypts mail](privacy-security.md#why-sioul-encrypts-mail).
