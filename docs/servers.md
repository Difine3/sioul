# What Sioul asks of a server, and how it waits

Several devices often sync with one account: a computer, a laptop, a phone and a tablet on one Nextcloud (calendars, contacts and files) and one mail server. Hosts protect themselves from abuse with limits: Nextcloud counts failed logins by address and, after ten in half an hour, answers `429 Too Many Requests` to every request from that address, for every device behind it (its admin manual, "Brute force protection", read 5 December 2026); apps' endpoints have rate limits of their own that answer 429 too; Dovecot accepts ten IMAP connections per user and address by default (`mail_max_userip_connections`). Devices at home share one address. Sioul keeps under those limits, and when a server asks it to wait, it waits.

## How often each part asks, per device

- **Mail**: one connection per address, kept open with IDLE (RFC 2177) where the server offers it, renewed every five minutes; the other folders get their round at those renewals (`crates/sioul-sync/src/fetch.rs`, `keep_open`). Without IDLE, a look every two minutes. Each action (moving, flagging, searching, the drafts' round) opens a connection of its own. A phone in the background signs in every fifteen minutes for the inbox alone (`crates/sioul-app/src/steps.rs`).
- **Calendars and contacts**: a round about every fifteen minutes (`crates/sioul-app/src/pim.rs`, `DAV_PAUSE`), moved by up to a tenth at random each time so that devices drift apart (`hostclock::spread`), plus one after each change made here and at most one in five minutes while the Tasks or Agenda page is shown. A round at rest is one PROPFIND of each home; a calendar or address book whose ctag did not change is not asked anything; one that changed is asked its changes by its sync token (RFC 6578), else by its ETags (`crates/sioul-sync/src/dav.rs`, `both_ways`, `pull`). `dav::tests::a_round_at_rest_asks_one_listing` measures it: one request for three calendars.
- **The sharing's folder on the server**: a pull once a minute on a computer, or on a phone with Sioul shown; every five minutes on a phone in the background, fifteen at night (`crates/sioul-sync/src/remote.rs`, `due`). A pull at rest is one PROPFIND of the folder; while another computer is open, its claims renewed each minute change the folder's ETag, and a pull then lists `leases/` and reads the claims that changed.

## When a server asks to wait

One clock per host, shared by every sync of the device and by its processes (the window, `sioul sync`, a phone's background service): `crates/sioul-sync/src/hostclock.rs`, kept in `$XDG_STATE_HOME/sioul/hosts.toml`, never shared between devices.

- **429 or 503** on any request (calendars, contacts, the sharing's folder, the notes' folder), or an IMAP server refusing a login with `[UNAVAILABLE]`, `[LIMIT]` or too many connections (RFC 5530): the host is waited for. With `Retry-After` (seconds or a date, RFC 9110 §10.2.3), the time it gives, a day at most. Without, a minute, then twice as long each time the host asks again, an hour at most, each wait moved by up to a quarter at random. Until then nothing is sent to that host by any part: the request fails at once, without the network, and says when it tries again. The round in progress stops sending there too: a PUT refused so leaves the next items for later instead of sending them into the refusal.
- **Said calmly**: the account's line says "The server asked Sioul to wait; it tries again at 14:20" (`sync-error-wait`), never as a problem; the sharing's panel says the server asked Sioul to wait.
- **The watchers** sleep until that time at least (`fetch::watch`, `dav::watch`); a nudge meanwhile only says it again.
- **A request that goes through** ends the host's wait.

## When a server refuses the password

A refused password does not get better by sending it again, and each try counts against every device behind the same address.

- **Kept as refused**, per host and login, by whichever part met it first: a 401 on the account's homes (a 401 on one calendar shared with you ends that calendar alone), on the sharing's folder, or an IMAP NO to LOGIN that is not a busy server.
- **Never sent again by itself**: every automatic request with that login to that host stops before the network, in every part and process, and asks for the password (the account's card offers to give it). Until 5 December 2026 a parked watcher tried the same password again after an hour, and the sharing's pull every minute, which alone would reach Nextcloud's ten failures in ten minutes.
- **Tried again when the person acts**: a new password saved (`secret::save`), refreshing everything (F5, which asks each account again), or the person's own try when adding an account or giving its password (`dav::Client::by_person`, `imap::open_by_person`). A request with that login that goes through clears it too.

## What an older device does

Version 0.1.x devices do not read `hosts.toml` and go on as before. The file is the device's own and does not travel; nothing in the sharing's format changed.

## No budget per host

The measures of 5 December 2026 (four devices on one account, at rest) come to some 60 requests an hour per computer to the files' server, a few to its calendars, one open IMAP connection per address: far below what Nextcloud's own desktop client asks (a look every thirty seconds by default). A cap per minute would only delay the sharing's news. The failure that locks accounts is a refused password sent again, which the clock above stops. A budget would come back if a host is found that limits by rate alone.

## Tests

`hostclock::tests` (the hosts' names, `Retry-After` as seconds and as a date, the backoff from a minute to an hour with its jitter, a wait and a refusal kept and cleared); `dav::tests::a_429_with_retry_after_holds_every_request_to_the_host`, `a_503_without_retry_after_backs_off_and_stops_the_round`, `a_refused_password_is_not_sent_again_by_itself`, `a_slow_server_sets_no_wait`, on the stand-in CalDAV server; `imap::tests::tells_app_passwords_apart` (a busy server is never a wrong password); `fetch::tests::a_refused_password_waits_for_another`. In this crate's tests, a stand-in that answers 503 while another thing is tested waits no time (`hostclock::real_waits` names those that wait as real servers do).
