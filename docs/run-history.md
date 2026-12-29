# Run History

A local record of a player's own attempts and clears, kept by aLogs on the player's PC, with a tab of its own.
**It stays off `main` until the owner has tested it and says it is perfect.**

The name shown to players is written in one place only (`alogs_history::NAME`); ids in code and on disk are neutral
(`history`), so another name changes nothing else.

## What it is, and what it is not

- It is a record for the player alone. It is **not** a list of what was sent to the leaderboards.
- **Nothing that sends reads it, and it knows nothing of sending.** Submissions, share links and "Send logs" never
  open its files, and a test fails when one of them names its crate, its folder or its types. What a player changes in
  these files can therefore never reach the leaderboards.
- It works without a sign-in, and with submissions off.
- It holds only what aLogs reads anyway, from the same looks at the screen. One thing follows from that: while a kind is
  recorded, the meter reads the game even if the DPS meter and the leaderboards are both off (it used to rest then).
  With every kind switched off it rests as before.

## What counts

An **attempt** begins and ends as below. Its result is one of `cleared`, `not cleared` or `unknown`. aLogs never
guesses: what it didn't see is `unknown`, and an unknown result counts as an attempt but in neither share.

| Kind | An attempt begins | Cleared | Not cleared | Unknown |
| --- | --- | --- | --- | --- |
| Interlink | the meter starts following the boss's bar in Interlink. Two bosses in one stage are one attempt. | the result screen shows the stage's full stars and a time under the limit | the result screen shows anything less; or the area was left while the fight was still open | aLogs or the meter was closed, another character signed in, or the fight was about to end when it was last seen and no result screen was read |
| Holo Battle Sim | the first level is entered. The whole run is **one** attempt, however often a level is tried again. | the Victory screen | the run's closing screen without a victory; or a new run began while aLogs had watched without a break | a new run began and aLogs hadn't watched all of it |
| Pathfinder Challenges (no reader for them yet) | the fight begins: movement is free. A Retry is an attempt of its own. Those that can be won only once count too. | "Victory" | the challenge was lost, its time ran out, or it was left | aLogs was closed or another character signed in before its end, or its end wasn't seen |
| Egg Heist | prepared, not shown: whether it belongs here is still to be decided | | | |

Notes:

- A bar that is lost and found again (the camera turned away, a menu was open) is the same attempt.
- A boss nobody hit is no attempt, and a fight aLogs never followed (its bar was never read) isn't recorded.
- The game gives full stars from about half the boss's health on. So full stars with no time left on the clock are
  "time ran out" when a tenth or more of the boss was left as its bar was last seen, and unknown otherwise: it may
  have gone down in the last second.
- A run the leader ended with full stars counts as cleared, like everywhere in aLogs, and says that the leader ended
  it. It is never a best time: the boss needn't have gone down.
- Left in mid-fight means: the bar was seen until a few seconds before, and at the party's pace the boss couldn't have
  gone down since. Otherwise it is unknown.
- A Holo Battle Sim run given up on its first level and begun again there with the same training counts once: the level
  counter shows nothing new. Given up on its last level, or the one before, is unknown: the Victory could have been
  missed. A run left for later that went on, or was replaced by the same training at a higher level, while aLogs was
  closed is taken for the same run.
- Switching a kind off ends what is going on of that kind as unknown.
- While nobody is known to be signed in to the game, nothing is recorded.
- A Holo Battle Sim run that was left for later isn't over. It stays "not finished" until one of the ends above.
- The share of clears is `cleared / (cleared + not cleared)`. Unknown and unfinished runs are shown beside it and
  aren't in it.
- "Personal best" is worked out from the record itself when it is shown. The game's "New Best Record" banner isn't
  used: it is about the party.

## The files

`<aLogs' data folder>/history/<UID>.jsonl`, one per character, beside `logs/` and never in it.

- One line of JSON per change, with the format's version (`v`) and what it is (`op`): `run` holds the **whole** run as
  it is now, and a run's last line counts. The other lines say that a run was deleted (`gone`, its id alone), that
  everything up to a time was (`cleared`), and that earlier runs were taken over (`taken_over`).
- A line is written with one write and flushed to the disk, off the meter's own loop.
- A crash or a power cut can only cost the last line. A torn line is skipped when the file is read, and the next line
  starts on a new one.
- A line of a newer version than the program knows is kept as it is and not shown.
- Deleting a run rewrites the file without it (a new file, then a rename), so it is really gone; its id stays noted, so
  that a late word about it or the earlier files don't bring it back.
- When outdated lines have piled up, the file is rewritten without them as the meter starts.
- What the disk refuses is tried again, in the same order, until the meter closes.
- `history/pictures/<UID>/<run>.jpg` is a small copy (960 px wide, well under 100 KB) of the look its result was read
  from. It is there without a sign-in and with "Keep screenshots" off, and it is deleted with its run.
- The meter and the app both write. A lock file keeps them apart.

Settings are under `history` in `settings.json`: `enabled`, `off`, the list of kinds not to record, and `show_earlier`
(on unless it says `false`). A new kind is one entry in `alogs_history::KINDS`.

## The tab

A logbook: a tab per kind, four totals, filters, and one list by day, newest first. A run opens in place, with its
picture, its team and what it takes to delete it. The options are on a page of their own behind "Options".

- A kind that is switched off leaves the tab, the totals and the exported table. Its runs stay in the file and come
  back with the switch.
- The totals are of the runs recorded as they happened; earlier ones stand beside them ("+ 12 earlier").
- "Best" is the best time of a boss (a stage, a training at one difficulty) among all the runs the tab has, whatever
  the filters say.
- While it is open, the page looks every two seconds whether the file changed. A run that came since it was opened
  is "New".
- Without a character that is being played, it shows the one recorded last.
- Names come from the screen: the page only ever sets them as text.

## Where it is in the code

- `crates/alogs-history`: `track.rs` (what counts and how it ended), `store.rs` (the files), `import.rs` (what a
  fight's summary says, earlier runs), `stats.rs` (shares, best times, CSV).
- `crates/alogs-meter/src/history.rs`: the meter's side. The rest of the meter has one-line hooks only, each on the
  list in `tests/history_apart.rs`, which fails on any other line that names the record.
- `crates/alogs-app/src/history.rs` and `ui/history.js`: the tab. The same test looks through the whole app and its
  pages: nothing else there may name the record, and the tab may ask the app only for its own `history_` commands.

## Earlier runs

The first time, runs aLogs already has files of are taken over once and marked as earlier ones. Unfinished attempts
weren't always written down then, so the tab says that their number may be incomplete, and shares of clears leave them
out. Only runs from before the record began are taken over, of the kinds that are switched on; they have no small picture.

## Still to decide

- The button over the game turns the plug-ins off ("aLogs off"). Run History isn't a plug-in, so it goes on recording
  then. Whether the button should stop it too is still to be decided.

## Pathfinder Challenges

Their reader is made elsewhere (branch `donneeee/duel-reader`) and tells of a beginning and an end. `Tracker::duel_started`
and `duel_over` take them; tests use made-up ones. What is left once the reader is in `main`: one hook for each in the
meter, and `State::Recorded` in `KINDS`. The time shown is the game's own whole seconds, of won fights only.
