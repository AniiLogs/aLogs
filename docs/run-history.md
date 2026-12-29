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
- It holds only what aLogs reads anyway. It adds no looking at the screen of its own.

## What counts

An **attempt** begins and ends as below. Its result is one of `cleared`, `not cleared` or `unknown`. aLogs never
guesses: what it didn't see is `unknown`, and an unknown result counts as an attempt but in neither share.

| Kind | An attempt begins | Cleared | Not cleared | Unknown |
| --- | --- | --- | --- | --- |
| Interlink | the meter starts following the boss's bar in Interlink. Two bosses in one stage are one attempt. | the result screen shows the stage's full stars and a time under the limit | the result screen shows anything less; or the area was left while the fight was still open | aLogs or the meter was closed, another character signed in, or the fight was about to end when it was last seen and no result screen was read |
| Holo Battle Sim | the first level is entered. The whole run is **one** attempt, however often a level is tried again. | the Victory screen | the run's closing screen without a victory; or a new run began while aLogs had watched without a break | a new run began and aLogs hadn't watched all of it |
| Pathfinder Challenges | not read yet | | | |
| Egg Heist | prepared, not shown: whether it belongs here is still to be decided | | | |

Notes:

- A bar that is lost and found again (the camera turned away, a menu was open) is the same attempt.
- A Holo Battle Sim run that was left for later isn't over. It stays "not finished" until one of the ends above.
- The share of clears is `cleared / (cleared + not cleared)`. Unknown and unfinished runs are shown beside it and
  aren't in it.
- "Personal best" is worked out from the record itself when it is shown. The game's "New Best Record" banner isn't
  used: it is about the party.

## The files

`<aLogs' data folder>/history/<UID>.jsonl`, one per character, beside `logs/` and never in it.

- One line of JSON per step (`begin`, `end`, `patch`), each with the format's version (`v`). A line is written with one
  write and flushed to the disk.
- A crash or a power cut can only cost the last line. A torn line is skipped when the file is read, and the next line
  starts on a new one.
- A line of a newer version than the program knows is kept as it is and not shown.
- Deleting a run rewrites the file without it (a new file, then a rename), so it is really gone.
- The meter and the app both write. A lock file keeps them apart.

Settings are under `history` in `settings.json`: `enabled`, and `kinds.<id>` for each kind.

## Earlier runs

The first time, runs aLogs already has files of are taken over once and marked as earlier ones. Unfinished attempts
weren't always written down then, so the tab says that their number may be incomplete, and shares of clears leave them
out.
