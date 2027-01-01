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

## Two links, both on the UID

1. **UID to Discord** (who owns the game account): `accounts.json` here, `game_characters.discord_id` on the site. One
   Discord account can have several UIDs. The site allows each UID one Discord account; a second one that proves the
   same UID gets a dispute, not a share of it.
2. **UID to name** (what it is called): `characters.json` here, `game_characters.character_name` on the site. Exactly one
   current name per UID; it needs no Discord. The site also keeps the names a UID had before (`character_names`), and
   the names others saw (`player_sightings`, which never sets a name).

Neither changes the other: choosing or removing a sign-in keeps the name, a new name keeps the sign-in, runs and history.
Nothing is matched by name alone: two UIDs with alike names stay two.

- **A name is taken** when the game menu or the Profile shows it next to the UID being played, read alike twice. A result
  screen's name only fills an empty one; another replaces an unproven one after a second run shows it.
- **A name change card, or a misread?** The same misread can come back every time, so repeating proves nothing, and only
  the player knows. Another name next to the UID, read alike three times, is asked about on the Dashboard ("Did you
  change your name?") and once over the game. Until a yes the old name stays; a no isn't asked again; reading the old
  name again ends the question (`menu.rs` `Rename`, `character_rename.json`). Link character still works too.
- **Stored runs** aren't rewritten. They belong to the UID, and the site looks the name up by it, so your own rows show
  the new name at once; the run's pictures and the names in its party stay as they were that day.

## The account switcher

General Settings, Account. It changes **whose account the app's pages show**, never whose sign-in a record goes with.

- **Auto switch on** (as delivered): the pages follow the game account that logs in. A sign-in picked by hand lasts until
  a game account logs in.
- **Off**: the pages stay with the one picked. Records still go to the game account's own sign-in, and nothing is sent
  for one without. When the pages show somebody else than the one being played, a line under the list says where its runs
  go. "Don't send anything" is a choice of the game account.
- **Several sign-ins at once**: each is a key the site made for aLogs (`alb_...`), one per person. The site puts no limit on
  them and no end date: a key works until it is signed out or revoked, or the account is deleted. aLogs keeps none of
  Discord's own tokens, so their expiry doesn't matter.
- **Adding a second person**: Discord's documentation has no way to ask for its account chooser (`prompt` is only
  `consent` or `none`). So once somebody is signed in, aLogs opens the sign-in in a private window that knows nobody
  (`auth.rs`). With a custom API address the sign-in opens in the browser instead: there the person has to change
  accounts on Discord themself.
