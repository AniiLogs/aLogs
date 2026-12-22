# Several people on one PC

A sign-in with Discord belongs to the **game accounts (UIDs) it was chosen for**, never to the PC. Whatever is sent for
a UID goes with that UID's sign-in or not at all; nobody else's ever stands in.

- **Who plays** comes only from the game's log of this session (`/prod/ClientInfo/<uid>_…`, `/prod/pet_jewelry/<uid>`:
  they only ever hold the player's own UID). A homeland's id isn't used (it is the host's). Until the log says, or after
  the game started again, nobody plays: aLogs waits and doesn't guess. Code: `crates/alogs-gamelog`.
- **`accounts.json`** (`%LOCALAPPDATA%\aLogs\meter`): the sign-ins, and for each UID its sign-in or "don't send".
  The app writes it (`crates/alogs-app/src/accounts.rs`), the meter only reads it; the rules are in
  `crates/alogs-protocol/src/accounts.rs`. It is as readable as the sign-in in settings.json was before (this Windows
  user's files) and is never in a log or a report. The page is only given the token of the account shown.
- **A switch** (`crates/alogs-meter/src/account.rs`): the fight, a run waiting to be sent, a rank read and the Party are
  settled under the account they were read for, then everything read is dropped, and the new UID's name (`characters.json`)
  and sign-in are used. The app's pages, checklists, photos and the site view follow.
- **The queue**: every item says whose it is (`uid`). The sender looks up the sign-in per item, so one on its way or
  waiting during a switch still goes as its own account's. Items of an account without a sign-in wait and hold nothing up.
- **A UID nobody chose for**: everything works, nothing is sent or queued. The Dashboard and one notice over the game say
  so. A sign-in made before any game account was known goes to the first one played, on a PC that has seen no other.
- **From 0.1.44 and earlier** (one sign-in in settings.json): one game account seen here keeps it. With several, nobody
  can tell whose it is, so it stays in the list and the player picks it for each. Queued items that don't say whose they
  are go only when the PC has one game account; otherwise they are dropped.
- **On the site**: a UID belongs to one AniiLogs account. Season ranks and Interlink week bests are one per game account.
