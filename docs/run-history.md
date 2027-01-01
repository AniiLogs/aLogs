# Run History

A local record of a player's own attempts and clears, kept by aLogs on the player's PC, with a tab of its own.

The name shown to players is written in one place only (`alogs_history::NAME`); ids in code and on disk are neutral
(`history`), so another name changes nothing else.

## What it is, and what it is not

- It is a record for the player alone. It is **not** a list of what was sent to the leaderboards.
- **Nothing that sends reads it, and it knows nothing of sending.** Submissions, share links and "Send logs" never
  open its files, and a test fails when one of them names its crate, its folder or its types. What a player changes in
  these files can therefore never reach the leaderboards.
- It works without a sign-in, and with submissions off.
- **One reading, two outputs.** A run is read once and its pictures are taken once. The leaderboards send that result,
  Run History keeps it, and each has its own switch that never touches the other's. Local records are switched on and
  off with "Keep runs on this PC" in the tab's options; the tab itself is always there.
- Two things are shared, both one way only. Which Battle Data card belongs to which player is worked out by the same
  two functions (`payloads::cards_of`, `lineup_names`). And the leaderboards write down which runs the site has
  (`logs/sent_runs.json`: kind, the run's id, UID, time, link), which the tab only reads, for its small mark.
- It holds only what aLogs reads anyway, from the same looks at the screen. One thing follows from that: while a kind is
  recorded, the meter reads the game even if the DPS meter and the leaderboards are both off (it used to rest then).
  With every kind switched off it rests as before, and so it does while aLogs is off.
- **While the game is read for this record alone, nothing of it goes to the site**: no run, newly read name, menu picture,
  level, collection, team or sighting (`Meter::keep_to_itself`, checked in `submit.rs` at the head of all that sends).
  What a resting meter has always sent still goes: the saved name of the account the game's log names, and online, AFK
  and offline by the game window that was known before. What was seen meanwhile counts as not sent, and goes once the DPS
  meter or the leaderboards are on again. A run already waiting to be sent is put away with its UID. It goes when they
  are on again or the meter closes, always as its own player's, whoever plays then. The meter starts this way, and the
  first look that can tell decides: while aLogs' capture stands still, whether the DPS meter is on isn't known, and
  that never counts as "on" (`Frames::switched_off` says `None`). Once it has read the game for the record alone, all of this lasts until one of the two is on, also
  when the record is switched off before. A name read meanwhile is saved with `kept`, and isn't sent until then.
  One that was read before and that the player confirms meanwhile (a new name, Link character) does go, with its proof. (What was queued before still goes, as while the meter rests.)
- **"aLogs off" stops it too.** While the button over the game has aLogs off, nothing is recorded, whatever the
  switches in the tab say; a run going on at that moment ends as unknown. "aLogs on" brings it back as it was, and so
  does turning on by hand any plug-in with a switch. A plug-in turned off by its own switch is not "aLogs off", and
  neither is a press while a plug-in the button doesn't control is still on. The tab and its options say in one line that
  aLogs is off.

## What counts

An **attempt** begins and ends as below. Its result is one of `cleared`, `not cleared` or `unknown`. aLogs never
guesses: what it didn't see is `unknown`, and an unknown result counts as an attempt but in neither share.

| Kind | An attempt begins | Cleared | Not cleared | Unknown |
| --- | --- | --- | --- | --- |
| Interlink | the meter starts following the boss's bar in Interlink. Two bosses in one stage are one attempt. | the result screen shows the stage's full stars and a time under the limit | the result screen shows anything less; or the area was left while the fight was still open | aLogs or the meter was closed, another character signed in, or no result screen was read and the fight was about to end when it was last seen, or the leader had ended it |
| Holo Battle Sim | the first level is entered. The whole run is **one** attempt, however often a level is tried again. | the Victory screen | the run's closing screen without a victory; or a new run began while aLogs had watched without a break | a new run began and aLogs hadn't watched all of it |
| Pathfinder Challenges (no reader for them yet) | the fight begins: movement is free. A Retry is an attempt of its own. Those that can be won only once count too. | "Victory" | the challenge was lost, its time ran out, or it was left | aLogs was closed or another character signed in before its end, or its end wasn't seen |
| Egg Heist | prepared, not shown: whether it belongs here is still to be decided | | | |

Notes:

- A bar that is lost and found again (the camera turned away, a menu was open) is the same attempt.
- A boss nobody hit is no attempt, and a fight aLogs never followed (its bar was never read) isn't recorded.
- The game gives full stars from about half the boss's health on. So full stars with no time left on the clock are
  "time ran out" when a tenth or more of the boss was left as its bar was last seen, and unknown otherwise: it may
  have gone down in the last second.
- **Where the game's own points say whether the boss went down, they decide**, for new and earlier runs alike
  (`by_screen`). After the last star they rise by at most 125 a star with the health the boss still has; only its end
  gives another 125 a star. So with full stars, 250 a star or more beyond the stars' own 1,000 each is a clear, also at
  the end of the clock, and 125 or less is none: time ran out, or ended early. That holds from week 4000 on in fights
  known to have one boss (a new season's middle fights go into `one_boss_in_the_middle` first). Points that weren't
  read, or lie between the two, change nothing.
- **From week 4000 on only all of the stars are a clear**, whatever a file says. Where it wasn't written down how many
  there were (aLogs does since the end of week 4000), the week's rule counts (`stars_there_were`): 15/30/15 for left, middle
  and right before that week, where 15 were a clear for any boss, and 20/40/20 since.
- Points that can't be right are left out (`Screen::points`): with one boss and stars missing, the thousands of the points
  are the stars, so 74,399 with 14 stars is a misread 14,399.
- A run the leader ended with full stars counts as cleared, like everywhere in aLogs, and says that the leader ended
  it. It is never a best time: the boss needn't have gone down.
- Left in mid-fight means: the bar was seen until a few seconds before, and at the party's pace the boss couldn't have
  gone down since. Otherwise it is unknown.
- A Holo Battle Sim run given up on its first level and begun again there with the same training counts once: the level
  counter shows nothing new. Given up on its last level, or the one before, is unknown: the Victory could have been
  missed. A run left for later that went on, or was replaced by the same training at a higher level, while aLogs was
  closed is taken for the same run.
- The level counter's first digit is sometimes missed (11/16 read as 1/16). A lower level that such a misreading would
  give is therefore believed only when the level after it says so too, or when Training Details was open just before,
  or when a closing screen without a Victory comes. (Read before the last level that was seen, Training Details is that
  run's own and says nothing.) A run given up on its first level without any of these isn't seen.
- A result screen seen again later can add to what is known and make a "not cleared" a clear. It never takes a clear
  away: only looks within half a minute of the first one correct each other, also to "unknown" when the later one read
  its time and its stars.
- Of a boss with a twin the health left isn't worked out from the damage dealt, which includes the twin's.
- Switching a kind off ends what is going on of that kind as unknown, a Holo Battle Sim run too. Switched off while no
  meter ran, the run ends as the next one starts. With every kind off, or the whole record, no meter opens the file: the
  run stays "not finished" until recording is on again.
- While nobody is known to be signed in to the game, nothing is recorded.
- A Holo Battle Sim run that was left for later isn't over. It stays "not finished" until one of the ends above.
- The share of clears is `cleared / (cleared + not cleared)`. Unknown and unfinished runs are shown beside it and
  aren't in it.
- "Personal best" is worked out from the record itself when it is shown. The game's "New Best Record" banner isn't
  used: it is about the party.

## The files

`<aLogs' data folder>/history/<UID>.jsonl`, one per character, beside `logs/` and never in it.

- One line of JSON per change, with the format's version (`v`) and what it is (`op`): `run` holds the **whole** run as
  it is now, and a run's last line counts. The other lines say that a run was deleted (`gone`: its id, when the run was and its time, and nothing else), and that earlier
  runs were taken over (`taken_over`).
- A line is written with one write and flushed to the disk, off the meter's own loop.
- A crash or a power cut can only cost the last line. A torn line is skipped when the file is read, and the next line
  starts on a new one.
- A line of a newer version than the program knows is kept as it is and not shown.
- Deleting a run rewrites the file without it (a new file, then a rename), so it is really gone; its id stays noted, so
  that a late word about it or the earlier files don't bring it back.
- **Nothing is deleted by itself unless the player asks for it.** With "How long runs are kept" (`keep_days`, always
  by default) runs that were over longer ago go for good, with their pictures, of every character: at once when it is
  chosen (asked first, with their number), then five minutes after aLogs' start and once an hour. They aren't noted as
  deleted, and older ones aren't got from the site either. What nobody was asked about stays: a Holo Battle Sim run
  that isn't over, everything in a folder that another aLogs uses too (no number of days can be chosen there), and
  what lies in a folder that is picked: with runs in it, the option goes back to always. The PC's clock can be wrong:
  after a jump (more than a day back or three days ahead) it is only believed two days later, and ages count from the
  look before the jump until then (`keep_looked`, `keep_wait`, `keep_sure`). While aLogs runs, a clock that is set
  ahead (by more than a day) is told from a PC that slept by Windows' own count of how long it has been running, so it
  can be set wrong several times in a row. Not covered: set ahead twice within two days with aLogs closed in between,
  and a clock that stays wrong for longer than two days. A run's age goes by the date it was recorded with, also when
  the clock was behind that day.
- A run an older aLogs took over from its files is seen by today's rules each time it is read (`track::by_todays_rules`);
  its lines stay as they are.
- Only a UID (digits) is a character. Older files have the word None where it wasn't known: those runs aren't taken over.
- Deleting everything notes each run's id the same way. No clock is asked: a run recorded later stays, whatever the
  PC's clock said before.
- Only files named like a picture of a run (its id, then `.jpg` or `.battle.jpg`) are ever counted, moved or deleted.
  Anything else a player puts into these folders stays where it is.
- That a character's earlier runs were taken over is also noted on the PC (`history-taken-over/<UID>`, empty), so that
  another folder doesn't get them a second time.
- When outdated lines have piled up, the file is rewritten without them as the meter starts.
- What the disk refuses is tried again, in the same order, until the meter closes.
- `history/pictures/<UID>/<run>.jpg` is a small copy (960 px wide, well under 100 KB) of the look its result was read
  from, and `<run>.battle.jpg` the same of Interlink's second page, Battle Data. Both are there without a sign-in and
  with "Keep screenshots" off, and they are deleted with their run.
- What Battle Data says of each player (average DPS, BREAK, damage taken, healing) is kept with the run, and added when
  the page is opened after the run was written. What wasn't read is missing in the file and "not seen" in the tab,
  never a zero.
- The meter and the app both write. A lock file keeps them apart.

Settings are under `history` in `settings.json`: `enabled`; `off`, the kinds not to record; `without`, the parts not to
keep (`result_picture`, `battle_picture`, `mates`); `dir`, the player's own folder (empty: the one above), and `dir_id`, the id in its
mark; `here`, this aLogs' own id; `old`, the folders that were moved out of, each until nothing about it is open: its id,
whether late runs are still to be copied from it (and up to when, if another aLogs uses it), and whether the player
should know of a copy there; `paused`, which
the button over the game sets and takes away (missing: the first look at the button settles it); and `show_earlier` (on
unless it says `false`), and `site_asked` (the question about the site's runs was answered), and
`keep_days`, `keep_looked`, `keep_wait` and `keep_sure` (above). A new kind is one entry in `alogs_history::KINDS`. The
meter reads only keys that `alogs-protocol`'s defaults have, so a new one that it needs goes there too. "Send logs" leaves the folders out, and the
meter's log has nothing of `history` at all.

### A folder of the player's choice

Records and pictures go there together (`crates/alogs-history/src/place.rs`).

- A run is always written to the PC first, into `<data folder>/history-waiting`. A thread of its own then carries it
  to the chosen folder, compares it there, and only then removes it from the waiting place. A folder that is slow, full
  or gone therefore never holds up the meter and never costs a run: it waits, the tab says so, and it joins the rest
  when the folder is back. Back in aLogs' own folder, whatever still waits goes there before anything newer does. A Holo
  Battle Sim run that is open in such a folder is asked for until it answers.
- The chosen folder holds a small file, `alogs-run-history.json`, with an id made up when the folder was first used.
  Without it, or with another id, the folder counts as gone, so another drive under the same letter isn't taken for it.
  Picked again by the player, what is there now is used. (Not told apart: a whole copy of the folder, which has the
  same id. The drive's serial number isn't used, because some network drives get a new one each time.) A folder only
  counts as one without a mark, or as an empty one, when it answers and its listing says so: a drive that is away for a
  moment looks the same.
- The same file lists which aLogs use the folder. One that another aLogs uses too is only ever copied: nothing is taken
  away there, and the tab says so before and after. It also counts how often an aLogs began to use the folder (`uses`),
  so one that came and left again is noticed too.
- A folder that is empty or already holds records is used as it is; in any other, and at the top of a drive without
  records, aLogs makes `aLogs Run History`.
  Records that are there are read, never overwritten. A `.jsonl` file whose lines aren't Run History's is somebody
  else's: it is never read, tidied, moved or deleted. A folder that can't be read is refused, never taken for empty.
- **Nothing is removed until old and new are proven to be different places.** Names can't prove it: a drive letter, a
  server's name and its address can all be one folder. So aLogs makes a file in each and looks that it isn't in the
  other (`place::apart`), for the pictures' folders too. If that can't be found out, nothing is removed. Before the copy
  a file in the new folder is enough (`place::another`), so a folder that is full or write-protected can be moved out of.
- **Moving** copies everything, compares it, and switches over. When the old folder stops answering at any point before
  that, the move has failed, and the old folder is whole and still the one in use. "Not there" is only taken for
  "deleted meanwhile" while that folder still answers. What waits on the PC and a full old folder refuses goes to the new
  one after the switch.
- **Files are removed only in the move itself**, right after the switch, and only if they are in the new folder byte for
  byte: of a character all of them or none. Whatever can't be proven stays, and the tab says in one line that a copy is
  still there, with "Open folder". What becomes of it is the player's to decide. If the old folder went away before its
  late runs were copied, the line says that runs may be there that are nowhere else, and to keep it.
- **A later start removes nothing.** It only copies runs that came to the old folder late, once, and only if that folder
  still has the id it had. While it can't be reached it is remembered, also over further moves, but
  not once the player goes to a folder without the runs. What was deleted in the new folder stays deleted. If aLogs was
  closed before the move's end, the start also deletes what was deleted in the old folder while it was copied.
- **What the player deleted or took out in the folder in use is their latest word.** Moving to a folder that still has an
  older copy takes it along: deleted runs, team mates and pictures don't come back from there. A run notes which of its
  parts were taken out (`mates_left_out`, `left_out`). The other way round, a run that is in the folder in use stays,
  though it was once deleted in the one it goes to. A picture taken out is noted with every run that is over, also
  with one whose picture is only in a folder used before.
- Of two states of a run in two folders, the one that says more counts, since nobody knows their order. Within one move
  the order is known, so the later one counts, whatever it says. The same goes for a page's picture that was read again
  during the move, by the files' times.
- An old folder that lies around the current one, or in it, is never offered as a copy to delete, also not after the next
  move. The disk is asked for that in the move alone; drawing the tab compares names only. Nor is one offered that has
  another folder with records in it (or folders more than three deep, where nobody looks), or that another aLogs has used
  since: seen at a start, at most a minute later while the tab is open, and before "Open folder".
- From a folder that another aLogs goes on using, or has used since, a later start copies only runs that began before
  this one left it and are over. What was deleted there is not taken over then.
- "aLogs' own folder" beside "Change…" leads back to the folder on the PC. The folder of aLogs' files, picked by hand,
  means the same.
- **Settings that can't be read are not "no folder chosen".** The app then carries nothing and answers with an error; the
  meter goes on with the settings it had, and reads them again at the next look. If it never could read them, it says so
  once in its log. A byte order mark at the start of the file is no fault.
- Deleting while the folder is away is noted on the PC and done when it is back.

`crates/alogs-app/src/history_model.rs` tests this with random orders of events against a plain list of runs. In a move and
in a start, each file operation of the thread that does it can be the one at which a drive goes away (for good, or for
one to eight calls), is full or refuses, aLogs is closed, or the player presses "Stop". Orders that once failed are kept
there. After a change to any of it, search longer than the normal test run does:
`ALOGS_HISTORY_ORDERS=5000 cargo test -p alogs-app history::model -- --nocapture` (`ALOGS_HISTORY_SEED`: where to begin).

Not in it, but in plain tests (`crates/alogs-history/tests`, `history.rs`): deleting everything, taking a part out, earlier
runs taken over, a newer aLogs' lines, teams, a drive that hangs instead of refusing. In no test: aLogs closed in the middle of
writing, deleting or tidying outside of a move or a start, a real network drive, and file locks between two PCs.

## The tab

A logbook: a tab per kind, four totals, filters, and one list by day, newest first. A run opens in place, with its
pictures (the result and Battle Data), its team's numbers and what it takes to delete it. The options are on a page of
their own behind "Options": the switch, the folder, the kinds, and the parts of each run, each with the space it uses.

- Switching a part off is for new runs; the tab then asks whether to remove what is already kept of it. A run's own
  result always stays.
- With local records off, what was kept before stays visible, under one line that says so, with the switch and the way
  to the player's runs on the site.
- A run the leaderboards sent has a small mark that opens it on the site. "Sent", not more: the site may still hold,
  hide or replace it. A Sim win is matched by its time: the sent one nearest to its end, at most three minutes after it.
- A kind that is switched off leaves the tab, the totals and the exported table. Its runs stay in the file and come
  back with the switch.
- The totals are of the runs recorded as they happened; earlier ones stand beside them ("+ 12 earlier").
- "Best" is the best time of a boss (a stage, a training at one difficulty) among all the runs the tab has, whatever
  the filters say.
- While it is open, the page looks every two seconds whether the file changed. A run that came since it was opened
  is "New", unless it was taken over from older files.
- A file that can't be read is said in one line; the options and the other characters stay.
- While the folder can't be reached the tab always says so, and shows no number that it can't know. What comes back with it isn't "New".
- Without a character that is being played, it shows the one recorded last.
- Names come from the screen: the page only ever sets them as text.
- In front of a run is a picture of its boss, or of the boss its training ends with. They are the site's public files
  (`crates/alogs-app/src/boss_pictures.rs`): each is fetched once, when the open page first shows such a run, and kept
  in aLogs' data folder (`boss-pictures`, never with the records). A request holds the file's name and nothing of the
  player's. Without a picture (no internet, a new boss, a challenger) a letter stands there; after an error the page
  waits five minutes. **After a game update** new Interlink bosses and a new Sim season have to be added there.

## Where it is in the code

- `crates/alogs-history`: `track.rs` (what counts and how it ended), `store.rs` (the files), `place.rs` (which folder,
  waiting, moving), `import.rs` (what a
  fight's summary says, earlier runs), `stats.rs` (shares, best times, CSV).
- `crates/alogs-meter/src/history.rs`: the meter's side. The rest of the meter has one-line hooks only, each on the
  list in `tests/history_apart.rs`, which fails on any other line that names the record.
- `crates/alogs-history/src/from_site.rs`, `crates/alogs-app/src/history_site.rs`, `site_runs.rs`, `small_picture.rs`: the runs
  of the player's account on the site (below).
- `crates/alogs-app/src/history.rs` and `ui/history.js`: the tab. The same test looks through the whole app and its
  pages: nothing else there may name the record, and the tab may ask the app only for its own `history_` commands.

## Earlier runs

aLogs has it done as it starts, without the game, for every character it has files of (`alogs-meter --earlier-runs`: the
meter's own takeover and nothing else of it; `history-earlier-runs` notes when, so that no old file is read twice). The
meter does the same for the character that plays, also at the same moment: a run has the same id either way.

The first time, runs aLogs already has files of are taken over once and marked as earlier ones. Unfinished attempts
weren't always written down then, so the tab says that their number may be incomplete, and shares of clears leave them
out. Only runs from before the record began are taken over, of the kinds that are switched on; they have no small picture.

## From AniiLogs

A player's own account on the site can have runs and pictures that this PC lacks. The first time the tab is open, a
character of this PC has a sign-in and something is missing, aLogs asks once whether to get them ("Get them", "Not now";
any answer, also Esc, is noted in `history.site_asked`, and the question never comes by itself again). Later it is in the
options under "Earlier runs", and beside "What is kept" on the empty page.

- **One way only.** `crates/alogs-app/src/site_runs.rs` asks the site. It only ever GETs, with a UID, the answer's own
  cursor or a run's id from that answer, and the sign-in, and it knows nothing of the record. `history_site.rs` puts what
  it hands over into the record. `tests/history_apart.rs` holds that, down to the lines that may call it. Not even how
  many runs are missing goes out: that is worked out here.
- **Each character with its own sign-in** (docs/accounts.md). One without, or with sending off, isn't asked for, and one
  that is refused doesn't stop the others.
- A game account's sign-in is looked up again before every request: one that was switched off or changed meanwhile isn't
  used any more. When only some characters could be asked, the rest is told beside it.
- **The player's own record of a run always counts before the site's** (`RANK` in `place.rs`), also when two folders join
  and when older files are taken over after the site's runs were got; the site's version only fills what is missing. A
  move to another folder takes along what was deleted.
- **Which of them** is the player's choice (`alogs_history::range`): all, since the newest season began, the last 30 or 7 days,
  or picked days, both whole, by this PC's calendar (a day can have 23 or 25 hours). It goes by the time the site has of a
  run, and holds for runs, for pictures and for what is filled in. Which run is which is still told among all of them. The
  numbers follow the choice from the answer there is, without another request. It isn't saved. Days that make no time
  (none, or the last before the first) get nothing, never everything. **After a game update that begins a season** it goes
  into `SEASONS`, newest first.
- **Which run is which is exact, never by likeness** (`alogs_history::from_site`): an Interlink run by its id, a Sim win by
  the second it was sent in and its clear time. One the record saw itself has another id: there it is the nearest that ended up
  to three minutes before, with the same clear time.
- **Nothing a run here says is ever changed.** It gets a picture it lacks, unless the player took that out. One from older
  files also gets what is empty in it and known there: a Sim run's team, how many stars there were, the second boss,
  points, and the whole party where there is none (`filled`). That comes along with the rest, once, and is no reason to
  ask. A run the record saw itself is left alone. What was deleted stays deleted. A Sim run the record saw itself and that was deleted since is told by when it began.
- What is switched off (a kind, a picture, team mates) isn't fetched or kept, also when that is switched while they come.
- New ones are earlier runs (`earlier`, and `from_site`), so they aren't in the attempts and the share of clears. How they
  ended is worked out by the same rules as for every run, not taken from the site.
- Runs come first, all at once, then the pictures, newest first, four at a time below normal priority, made as small as
  the meter's (`small_picture.rs`, with Windows' own decoders; WebP needs Windows' WebP extension). They are written like
  everything: on the PC first, then to the player's folder. While that folder is away nothing is asked, since nobody
  knows what is missing.
- Stopped, cut off or closed: what has arrived stays, and the next time goes on with the rest. A picture the site doesn't
  have, or that is none, isn't counted as missing again until aLogs is started anew. A folder changed meanwhile ends it.
- The runs the site has also go into `logs/sent_runs.json` (at most its 2000), so that they open there. That is
  `site_runs.rs`'s work; the record goes on only reading the list.

## Pathfinder Challenges

Their reader is made elsewhere (branch `donneeee/duel-reader`) and tells of a beginning and an end. `Tracker::duel_started`
and `duel_over` take them; tests use made-up ones. What is left once the reader is in `main`: one hook for each in the
meter, and `State::Recorded` in `KINDS`. The time shown is the game's own whole seconds, of won fights only.
