# aLogs — patch notes

Each `## x.y.z` section becomes that version's GitHub Release notes (`npm run release`). Write for players: what
changed for them, not how it was done. Group under the headings that apply: **New**, **Improved**, **Fixed**.

## 0.1.37

### New
- **Your seat is linked even when the result screen went by too fast:** if you played an Interlink run to its end but left the result screen before aLogs could read it, your run can't be sent; aLogs now tells the site you were in that run (your seat and name only, no score), so your place in a team-mate's copy is linked to you.
- **A Dev menu in the Beta Menu (betas only):** a tab each for Core, the DPS meter and the leaderboards: proposed changes to their speed, smoothness, accuracy and memory, each with its own switch, with filters by risk and type, so each can be tested alone. Anyone on a beta sees it. All are off at every start unless you make one Persistent, which starts it on through restarts and updates until you undo it or that setting changes in an update. Only make one Persistent once you've tested it and decided it's no risk for you. With all off, it works as in 0.1.36.
- **Cyrillic names:** teammates with Cyrillic names (Дмитрий, Юля) show on your runs as they are, not as Latin look-alike letters, on the result, Battle Data, Party, menu and Profile screens. A name only of letters drawn the same as Latin ones (Анна, Ева) can't be told apart on screen and still reads in Latin letters.
- **Your Interlink runs show how many times the boss was broken:** aLogs now sends the meter's break count for each boss with the run, and the site's run view shows it as Breaks after the buffs (each boss's count when the meter kept one, else the fight's total). Runs you sent before this get theirs too: once, aLogs sends the counts its saved fight logs hold.
- **Interlink runs also send pictures of the fight:** with each Interlink run aLogs sends to the leaderboards, it now also sends up to six pictures of the top of the screen from the fight, and the meter's own log of the fight. They go a little after the run and its Battle Data, never while your keys and controller are held, and only while Attach the screenshots as proof is on. Once sent they are removed from your PC unless Keep screenshots is on.

### Improved
- **The AniiLogs tab opens the site at its new home, aniilogs.app:** run and placement links you click there stay in the tab instead of opening your browser.
- **The DPS meter reads the boss bar more truly and sooner:** a small mark the game draws on the bar is no longer taken for the end of the boss's HP, a fight counts from the moment its bar is first seen (not from when the boss's name is read), a reading far below the last must hold for a moment before it counts, and between fights the meter looks for a bar twice as often. The HP % shows the moment the bar does, without waiting for the boss's name to be read, and it now stands under the bar in front of the HP numbers instead of on the bar.
- **The yellow border is gone from menus on Windows 10:** result, Party, menu and Battle Data screens are still read from the game window alone, but aLogs now copies it a way that makes Windows draw no border. The border only shows for the few seconds aLogs takes control to record a leaderboard run, with Capture only the game window switched on, while a window covers the game when you are tabbed out, or on a PC where the new copy comes out black.
- **The meter and Sanctum Helper are rebuilt, with less to install:** they work as before, and the download is about 46 MB instead of 80.
- **Sanctum Helper no longer needs Microsoft's .NET runtime:** the installer no longer asks to download it.
- **Seven tested speed-ups from the Dev menu are now standard** (and leave it): faster boss HP and xN counter reads in fights, a cheaper screen-change check, proof pictures made once when a record is sent again, no update check or photo upload during a boss fight, and fewer repeated capture lines in the log. Same readings as before.
- **Installing aLogs for the first time looks like aLogs:** the installer opens a small aLogs window, the same as the updating one, instead of Windows' installer pages: pick a desktop shortcut and starting with Windows, press Install, and aLogs opens when it's done. If anything goes wrong, the full installer opens instead.
- **A Performance tab in General Settings:** the options that make aLogs lighter on your PC (or heavier, for finer readings) now sit together, in a section for each add-on, under one main switch, Performance toggles. Off (the default) runs aLogs as it's built; on, your choices apply, and turning it off keeps them for next time. The priority (from General) and how often the meter looks and reads during a fight (from the DPS meter's settings) moved here; if you had changed one, the main switch is on for you, so nothing changes. Two options are new from the Dev tab: the screen capture can wait behind the game and OBS on your graphics card, and Sanctum Helper's corner map can redraw at most about 80 times a second instead of on every frame of a 120 Hz or faster screen.
- **See what each part of aLogs uses (General Settings › Performance › Diagnostics, off unless you turn it on):** if aLogs seems to slow your PC, switch it on and report the problem: once a minute the log then says how much of your processor the meter, the app, its windows and Sanctum Helper each take, next to the game and all your other programs together (no other program is named).
- **aLogs notes it when its window freezes:** if the window stops answering for 5 seconds ("Not Responding"), aLogs writes down which part of the program it was stuck in and the names of the last things the page asked for, and again at 30 seconds. A crash inside aLogs gets a line too. Nothing of yours is in it, and it only leaves your PC inside a report you send (Dashboard › Report a problem), so after a freeze: start aLogs again and send one.
- **The program file says which build it is:** alogs-app's Properties › Details shows the beta and build under Product version ("0.1.37 B15 (RC22)"), not only "0.1.37".
- **Sanctum Helper says the difficulty you chose each time you open the party screen** ("Normal Mode chosen."), not only when it changes.
- **Sanctum Helper runs with the game:** it starts within a few seconds of the game opening and stops a minute after the game closes (a minimized game keeps it running), instead of running whenever aLogs is open. Its page still works with the game closed, and says it starts with the game.
- **Sanctum Helper knows a Sanctum's layout as it loads:** the game's own log names each Sanctum while loading it, and the map now takes the layout from that, instead of working it out from the minimap (6 to 30 seconds, and now and then a wrong first guess). If the game doesn't name it, the minimap decides as before.
- **Fewer pictures saved on your PC:** the sample screens the meter kept for checking its readers, and the copies of each leaderboard proof with the DPS window drawn on it, are now saved only while Captures & logs › Save test pictures is on. The proof that's sent is the same.
- **Priority (General Settings › Performance) is the one control and does what it says:** Higher runs aLogs, the meter and Sanctum Helper above normal; the meter's text readers run below normal with Lower, normal otherwise. The two Dev menu switches that changed this are gone.
- **Player names are read side by side:** the names on the result, Party and Battle Data screens go to aLogs' Latin, Korean and Cyrillic readers at the same time instead of one after another. A screen's names take about half a second, so a run is on its way sooner after the result screen comes up.
- **Egg Heist results are sent the way Interlink and Holo-Battle Sim's are:** once the end screen comes up, aLogs holds your keyboard, mouse and controller until the match is sent (and, when it presses Next for you, on through the loading to the rank screen until your rank is sent too), then lets go at once. One notice shows per match, not one for the match and another for the rank. Take control for at most (Automation) is the limit, and Ctrl+F12 always takes control back. The Block from the fade to black switch is gone: Automation and Blocking decide it.
- **The About page fills a wide window:** from 1280 px wide, what aLogs is sits beside Updates and Source code, and the patch notes run in two columns underneath.
- **A size limit for the meter's pictures (Captures & logs › Size limit, 1 GB unless you change it):** when its pictures and diagnostics together go over it, the oldest go first; a record waiting to be sent, your character's proofs, the fight logs and anything from the last hour are never touched. Keep screenshots' last choice is now No time limit: with it and No size limit, nothing is deleted.
- **Every leaderboard record says which version of the game it was played in,** Interlink weekly and best scores and Egg Heist ranks too.
- **A notice stays up whenever aLogs has your controls:** while aLogs holds your keyboard, mouse and controller to capture a result, its notice stays on screen until you have them back, and if nothing else is showing, one says which results it is capturing ("Capturing your Interlink results", Egg Heist or Holo-Battle Sim).
- **Holo-Battle Sim runs give your controls back sooner:** the proof pictures sent with a run are now prepared several at a time, about 3 s sooner for a Sim run with its Gizmo views and a little sooner for every other run.
- **When the leaderboards can't be reached, you get your controls back at once:** your run is captured and saved, a notice says the site can't be reached, and everything saved goes once it's back, with one notice saying how many leaderboard submissions were sent.

### Fixed
- **The leader's Special Offering is read on the controller layout:** on the Party screen's controller layout, aLogs often never read the Special Offering the leader picked, so your Interlink run was sent without it. It now reads it on both layouts, and a moment when something covers the icon no longer clears a pick it already read.
- **Your controls come back sooner after an Egg Heist rank screen:** aLogs held your keyboard, mouse and controller until the match's update with its pictures had been sent as well as your rank, about 3.5 s. Now your rank goes first and you get your controls back as soon as it is sent; the match's pictures follow on their own.
- **Sanctum Helper's map shows the egg steadily while you're twined with an egg:** your marker kept switching between the arrow and the egg, sometimes several times a second. It now stays an egg until the arrow is really back, or no egg has been seen for 2 s.
- **Screens are read in your homeland too:** aLogs stopped reading the game altogether in a homeland, so after an Egg Heist match queued from home, the rank screen the game shows there was never read and your rank and Egg Emperor stars on the leaderboards stayed as they were. A homeland is now read like anywhere else, at the usual pace, and the overlay button follows the game's icons there too; aLogs only skips looking for boss bars, since there are no fights there.
- **A zero in a player's name is no longer sent as a capital O, nor a one as an l:** Windows' text reader mixes up 0, O and o, and 1, l and I. On the result screen, in Battle Data, on the Party screen (Interlink and Egg Heist), on the battle prep screen and on your menu and Profile each of them is now told by its own shape against the game's font (an o is a small letter's height, a 0 narrow, an O round; a 1 has a flag and is twice a bar's width; an l stands as tall as a b or a k, an I as a capital); when that isn't clear, the name stays as read.
- **A misread boss level no longer makes the DPS far too low:** a boss at Lv 65 read once as "Lv.6%" was taken for Lv 6, and the whole fight was counted on a 26 times smaller HP. The level now has to be read the same twice before a fight starts (once is enough when it is the level that boss had there a moment ago, and a different one needs three), a level with a stray symbol stuck to it doesn't count, and a level read wrong is put right in the fight, its damage with it. The level's digits are now also read against the game's own font, and when that read and the text reader agree the fight starts at once; when they disagree the level is read again. Interlink fights that start on the level of your last Interlink fight are put right the same way when the boss's title shows another level, also two-boss fights.
- **The DPS meter keeps the boss bar's true ends for the whole fight:** it sometimes took something near the bar's end for its edge (the end of the boss's HP, a hit's flash, the counter's "1", the sky, the "250%" badge), and the damage then stood still or jumped ahead by up to a twentieth of the boss's HP that wasn't dealt. Now the bar's two ends are held once they've been seen the same a few times, a hidden end (a badge, an icon, a hit) no longer makes the meter look for the bar again, an Interlink fight is always read on its own bar, and a reading taken where the bar's ends just changed waits one more look before it counts.
- **Every player on the Party screen goes with the run, even when a name can't be read:** a seat whose name aLogs couldn't read was left out, with its Aniimo, level and CP. It is now sent for its seat without a name, and your own seat (the yellow one) takes your character's name. A name made of two symbols is kept too.
- **A run never goes out with the team of the run before:** when aLogs didn't see a run's Party screen, it could send the previous run's Party (its players, picture and Overtime) with it. A run now only goes with the Party screen read for it.
- **A run waiting hours to be sent keeps all its pictures:** if a leaderboard record couldn't be sent for a while (offline, or the site unreachable), the hourly cleanup could delete its Party screen and Holo-Battle Sim gizmo pictures after 6 hours, so the run went without them. Every picture a waiting record needs is now kept until it is sent.
- **Players with a one- or two-character name keep their place in a run:** a name like "7" or "ab" on the Party screen was taken for a stray mark and dropped, so the run went out without that player's seat, Aniimo, level and CP, even when it was your own. A short name is now kept when it is all that stands beside the seat's 1P-4P badge.
- **Battle Data is read when you play with a controller:** the game then shows a button prompt under the cards and draws them a little higher, and aLogs only knew where they sit with mouse and keyboard, so a run's Battle Data numbers and names came out blank. Both layouts are read now.
- **Holo-Battle Sim no longer counts a gizmo twice:** when one name was missing from a look at the scrolling gizmo list (a row cut at its edge), the whole look was added again, and a run could be sent as 38 of 32. The looks now line up with a name or two missing, and a group read as more than its badge says is sent as unread.
- **A fight's pictures are saved from its first moment:** the hourly cleanup could remove a fight's picture folder while it was still empty at the fight's start, so that fight's pictures failed to save.
- **A last check before anything is sent to the leaderboards:** no player can go out named twice, and every Aniimo sent is one from the game's own list. A nickname or a half-read name is never sent as a species (the nickname is kept as a nickname), so misreads are stopped in aLogs instead of being fixed on the site afterwards.
- **No more stutter while another window is focused (Windows 10):** when you clicked another window, aLogs changed to a slower way of looking at the game, four times a second, and each look made the game hold a frame about twice as long. Now it keeps looking the normal way for as long as no window covers the game: a window on another monitor, for one. With a window over the game, it captures the game window alone on the graphics card, as on Windows 11; Windows 10 draws its yellow border round the game while that runs, behind the window that covers it.
- **aLogs is lighter on your PC, with nothing read differently:** work that ran where it couldn't be used now stops. Sanctum Helper no longer copies the screen when you hold its key outside Egg Heist (Left Ctrl in the open world did it about 60 times a second), and its mouse hook, controller reading and map reading rest when they have nothing to do. The controller panel stops reading pads once you leave it, and an updating window can no longer be left running. The meter finds the boss bar about twice as fast, skips reading your HP number again when the picture hasn't changed, and no longer checks every picture for the Egg Heist fade outside a hold.
- **Performance › 60 fight reads a second works:** picking it in the Performance tab did nothing; the meter stayed at 30.
- **Changing how long the fight result stays up no longer ends a running fight**, and a priority change now reaches the meter's text readers straight away.
- **Sanctum Helper keeps your run when the game is minimized** (alt-tab in fullscreen counted as the game closing and forgot the layout after a minute), and its toggle mode no longer turns on from Ctrl pressed in other apps.
- **Players' names read more carefully:** a Korean name is no longer sent as a Latin word on a PC where it can't be read (it's left blank and read again), one player can't fill two Party slots, a player is only marked AI after two reads agree, and the Party screen's names are checked against the result screen's, so a misread one takes the result screen's name.
- **A run no longer goes out with another run's players:** when you played two Interlink runs in a row with the same number of players, the Party screen could keep the names from the run before for the seats whose players had changed. Each lobby's names are now read fresh, a new player taking a seat is picked up within two looks, and when the result screen has clearly read a different player in a seat than the Party screen, that player's name is sent.
- **aLogs opens again from the tray:** after you had visited the Site tab, closing aLogs to the tray and then clicking its tray icon or Open did nothing; it comes back now.
- **Your Aniimo are known by their picture, not their name:** now that Aniimo can be given their own names, the lead Aniimo on each Party screen card is read from its head portrait, like the team below it, so the right species goes with your runs and Egg Heist matches whatever you called them.
- **Sanctum Helper keeps your place on the map:** after you close the in-game map it no longer moves you to a spot it only guessed, and when you leave a Sanctum it looks at all ten island doors and puts you at the one you went in by, not at some other blue door.
- **Sanctum Helper remembers the door you went in by, even through a restart:** if aLogs or Sanctum Helper restarts during a run, the door you entered a Sanctum by and the boat landing your run began at come back, so the map still starts you at the right door.
- **Sanctum Helper finds the layout from the door you came in by:** going in by a blue door, it now starts looking from the Sanctum's blue door instead of the orange one, so the layout is found in seconds.
- **Sanctum Helper keeps the layout through long fights:** a run timer hidden for more than 90 s (a fight, a menu) no longer makes it forget the Sanctum while you're still in the run.
- **Your place on the island holds near the Sanctum doors:** standing still on open ground no longer makes the marker jump around, and the blue door you come out of is now told apart from the others by the paths around it, so you're no longer put at a door on the other side of the island.
- **Interlink runs are sent right away:** a run goes to the leaderboards as soon as its result screen is read, with or without Leaderboards › Automation. It used to wait up to 45 s for its Battle Data, so with nothing opening Battle Data the run and its notice came 45 s late.
- **One notice per run, and it says when your ranking changed:** a run sent to the leaderboards gets a single notice as soon as it is sent: "Interlink run submitted" (or Holo-Battle Sim, Egg Heist) when it counts as a run, "Interlink ranking updated" with your place ("#2 of 41") when it beats your best. Its Battle Data and fight pictures, sent after it, no longer bring "Interlink run updated" twice: they only bring a notice when they raise your ranking. "Sent" reads "submitted" on every notice.
- **Battle Data is added to the run it belongs to:** once Battle Data is read, whether aLogs opened it or you did, it is added to the run already sent, up to 3 minutes later. A number or name that a later read of the result screen corrects is added the same way. With Leaderboards › Automation on, your presses stay ignored until Battle Data is read and sent.
- **A record no longer gets lost when you quit or restart aLogs right after a run:** quitting before a run was sent used to drop it. It is now sent (or queued for the next start) as aLogs closes.
- **Names on the result screen are read once the screen has settled:** aLogs used to go by its first look at the result screen, which could still be fading in, so a name came out wrong and showed up on the boards as an extra "unclaimed" player. It now waits until two looks in a row read the same names and numbers, about half a second, before it clicks View Battle Data or sends the run, and takes the proof picture then.
- **A "Dealt the Last Strike" highlight no longer holds a run up:** that highlight has no number, and aLogs waited for one, so in those runs View Battle Data was clicked about 4 s late.
- **The meter keeps counting through a burst of damage:** when a boss lost several health bars within a couple of seconds, the meter stayed on the old bar and showed a fraction of the damage for the rest of the fight, so a kill could be saved with 6% of the boss's HP. It now follows the bar counter: the total is right, and a kill counts the boss's full HP.
- **Special Offerings that share an icon are told apart:** a run could be sent as "Charged Impact or Crushing Momentum" or "Essence Leech or Resurgence". aLogs now checks which one the game offers that week and sends that one.
- **Bots are told apart from real players by what the Party screen shows:** a team-mate is counted as a bot only when it has one of the game's bot names and no CP on its card. A real player could be sent as a bot before, and was then left out of the run's credit.
- **Game data is read where the game keeps it:** values that many rows of the game's tables share were read from the wrong place, so some came out wrong: an Interlink week's season and its Special Offerings, two bosses' HP multiplier, and the rarity of Holo-Battle Sim gizmos (11 gizmos listed as Special are Normal or Uncommon). They now read as the game has them.
- **A team-mate's new best is no longer taken for yours:** the result screen's "New Best Record" banner shows when anyone in the party sets a new best, and aLogs counted it as your own, so on the next battle prep screen it sent your unchanged best again (with an "Interlink best updated" notice). Your best now only comes from the menus and only goes again when it changes.
- **Breaks are only counted when the boss is really broken:** a break was counted when a skill animation hid the boss bar (a flash where the bar was read as an empty gauge), or when the gauge was misread as empty for a moment. The gauge now has to stay empty for half a second, read on the bar itself.
- **The break gauge reads what the game shows:** the lock icon on the bar's corner (the boss can't be broken) was read as an empty gauge and counted as a break, and the HP numbers sat over the gauge's right third, so a fuller gauge read as ending there and flipped to "refilling" while it was only going down. The gauge is now read beside the icon, no break counts while the icon is up, and the HP numbers sit just under the gauge. In the open world and Holo-Battle Sim the break shows the moment the boss is broken (the game's "250%" badge), and the refill when its white line starts to grow; one broken spell is one break, even when a cutscene hides the bar in the middle of it. The gauge is also read when the bar is found a few pixels off, and Holo-Battle Sim now finds and holds its bar the same way as the open world.
- **The button over the game blinks less on older installs:** if it was still set to hide after 0.3 s, the old default, it now waits 0.75 s like new installs. If you want 0.3 s, pick it again in General Settings › The button over the game and it stays.
- **Holo-Battle Sim: every gizmo is read, quickly and reliably:** aLogs now sees the exit gate's button on every ground and takes control at your press; on the Victory screen it opens the Gizmo screen at once (with a controller too), clicks All and captures the list as it scrolls, in a few seconds, then reads every gizmo by name once you have control back (upgraded Cores like Fervor Mask α count as 2). A notice says when it's scanning, and while it does your keyboard, mouse and controller don't reach the game.
- **Holo-Battle Sim: your team is known by its pictures:** each Aniimo on the Victory screen is read from its card art, so the right species goes with your run even when you gave it a nickname (the nickname rides along). An equipment card in a team slot is no longer taken for an Aniimo.
- **Holo-Battle Sim: every gizmo count is read:** the numbers under the gizmo icons are read one by one against the game's own digits. A lone 1 used to be missed, or two counts run together (7 1 2 4 1 read as 71, 24, 11), and the run went without its counts.
- **Block from the fade to black is off until you turn it on:** its switch showed off, but on installs that had never changed it the meter blocked button presses anyway.
- **Settings text:** "Block from the fade to black" no longer says it's off by default.
- **Notices are the right size before your first fight:** a notice that showed before any fight since aLogs started (a best read from the battle prep screen, for example) was drawn as if for a 1080p screen: half size on a 4K screen, and in the wrong spot. It now goes by the game window from the start.
- **A result screen can't be skipped before aLogs has read it:** at the end of an Interlink fight your keys, mouse and controller are now held from the fade to black, not from when the result screen is first read, so a quick press no longer skips the result and loses the run. aLogs only looks for that fade in the fight's last few seconds (its countdown, or the boss on its last bar), lets go at once if the fight goes on, and never longer than 6 seconds without a result screen.
- **Up to date with the game's 26 November update:** Sanctum Helper's maps follow the update: Sanctum 31 is no longer one of the Nightmare and Chaos layouts (its golden-key room is gone, its end rooms are hallways now), and the chests and nests the game moved show where it now puts them. The DPS meter's boss list and Interlink HP-bar table are the new game data's; readings are the same.
- **Sanctum Helper shows the boss room:** in the Sanctums that have one (38, 61 and 62 among the Nightmare and Chaos layouts), its map now frames the boss room and labels it, Radar and Compass point to it, and its Legendary chest shows as always there, as a key room's does. It goes with Limited-Time Challenge under Markers.
- **Sanctum Helper no longer shows a wrong map in a Sanctum it doesn't know:** when the game's log names a Sanctum it has no map for (one the game adds before Sanctum Helper is updated), it no longer guesses a look-alike layout from the minimap; holding the map key says it has no map for that Sanctum yet.

## 0.1.36

### New
- **Each part of aLogs runs on its own switch:** the DPS meter, Sanctum Helper and sending to the leaderboards turn on and off separately, and none needs another. With the DPS meter off, your records are still sent and Sanctum Helper keeps running.
- **The button over the game turns everything off, and back on:** one press turns off the parts it controls, the next brings back the ones that were on. Pick those parts in General Settings › The button over the game.
- **A status line in the sidebar** under a part that needs a look: not signed in to the leaderboards, Sanctum Helper needing .NET 9, or a part stopped after errors.
- **Egg Heist runs have their party:** who played, their lead Aniimo and their team are read from the Party screen and sent with each match.
- **Egg Heist's rank screen is read and sent after a match,** on keyboard or controller, with the points that match gained or lost.
- **aLogs can press Next on Egg Heist's end screen:** with Leaderboards › Automation on, it moves on to the rank screen once the end screen is read. Turn just this off under Sanctum Helper › Egg Heist on the leaderboards.
- **Inputs are held until a run is sent:** with Leaderboards › Automation on, your presses are ignored while a result is read and sent, so nothing gets skipped. The notice shows, then they come back, after 10 seconds at most.
- **Show an example of the DPS window:** DPS Meter › Overlay can show it with made-up numbers, so you can place it without a fight.
- **Windows 10: capture only the game window:** a new switch in General Settings keeps other programs' overlays out of what aLogs reads and out of your proof pictures. Windows then draws a yellow border round the game while aLogs is capturing. About explains both ways.
- **A heads-up about Discord's overlay:** Discord draws it inside the game's own picture, so it ends up in proof pictures. aLogs says so once, with where to turn it off.

### Improved
- **Result, Party, menu and Battle Data screens are read from the game window itself on Windows 10,** so nothing on top of the game gets into what's read or sent. Windows shows its yellow border for a moment while one of these screens is up, even with the switch above off.
- **Runs are sent sooner:** a run goes as soon as its pictures are taken and its numbers are read, and your inputs come back right after.
- **Battle Data opens sooner:** View Battle Data is clicked as soon as the result screen is read, and moving your mouse no longer pulls the click off the button.
- **Party screen reads take under half the time,** with the same answers.
- **Scores the site already has aren't sent again:** this covers a menu best on your board row and an unchanged Egg Heist rank.
- **Checking for updates copes with GitHub hiccups:** it tries again when a download server has trouble, and an update it found still shows if its download fails.
- **The updating window** shows the animated aLogs icon and says which beta it's installing.
- **Notices belong to their part:** each shows only while its part is on. "Tell me when a record is sent" moved to Leaderboards › Sending.
- **A problem in one part no longer stops the others:** only that part stops and the sidebar says so. Turn it off and on to try again.
- **Lighter with only sending on:** with the DPS meter off, bosses out in the world aren't followed.

### Fixed
- **Teams on the Party screen** are read far more often, look-alike Aniimo aren't mixed up, and each run sends its own teams instead of the previous run's.
- **Special Offerings and Season Buffs** are read wherever the game draws the panel, including offerings like Resurgence, a change made late, and someone else's party. Your own lobby's Season Buffs no longer go with their run.
- **Party screens aren't missed or cut short:** one is read right up to the fight, even when its title reads oddly. A name missed on one read no longer drops that player, and lead Aniimo and your own name stay on their cards.
- **Battle Data numbers are read far more strictly:** each comes from its own spot on its own card once the cards stop moving, and only goes out after two reads agree. One player's numbers can no longer land on another's card.
- **Result pictures are the screen that was read,** never a loading screen the game had moved on to.
- **Names go to the leaderboards correctly:** a misread on the Party screen can't replace a clearer read from the result screen, a Korean name read from your menu or Profile stays Korean, and AI teammates the game renames stay marked as AI.
- **Egg Heist results are read properly:** Loot This Match and Total Defeats are sent once two reads agree, a match can't be sent twice, and leaving the rank screen quickly doesn't lose your rank.
- **Sanctum Helper's maps in Egg Heist:** they stay up after Interlink or Holo-Battle Sim and with the "Escape Condition" panel showing, and they go away after you leave. They no longer show in a Pathfinder challenge.
- **Sanctum Helper keeps your spot on the map screen:** backing out of the map (M, or Select on a controller) carries on from where you were.
- **The DPS meter no longer starts on the Party screen:** a player's title banner there could pass for a boss bar.
- **HP labels stay put:** a boss bar read short could put a label over its right end, and then labels disappeared or the HP % froze.
- **Dragging the DPS window or an HP label no longer loses it off screen,** and a spot saved off screen is forgotten so the window comes back.
- **General Settings no longer has a second scrollbar.**

## 0.1.35

### Fixed
- **Holo-Battle Sim's Gizmo screen** is read again after a win without a first clear: that Victory screen has no
  Rewards Earned row, so its coins, gizmo counts and gizmo row sit lower, and aLogs read none of them and gave
  control back at once. It reads both layouts now, and opens the Gizmo screen at the right spot.
- **Holo-Battle Sim's gizmos** are recognised when aLogs starts while you're already in a Sim run.

## 0.1.34

### Fixed
- **Holo-Battle Sim wins** are sent again when the last boss's bar vanishes on the kill: the Victory screen is read
  even while the meter is still waiting for that bar, so leaving it quickly no longer loses the run.

## 0.1.33

### New
- **A notice when a record is sent:** each time a run, a Holo-Battle Sim win or your Egg Heist rank reaches the
  leaderboards, a small notice over the game says what was sent and to which board ("Interlink run sent · Alpha
  Scorchhowl · 17 stars · 17,061"). Set it up in General Settings › **Notifications**: where it shows (top right,
  top middle, middle right, middle left, or anywhere you drag it), how it comes in (fade, slide or drop), or turn it
  off. Sanctum Helper's notices ("Chaos Mode found") show the same way and wait their turn, so two never overlap.

### Fixed
- **Beta Menu bug reports** say which aLogs you're on, not an old test list's build.

## 0.1.32

### Fixed
- **Sanctum Helper's Auto difficulty** reads the party screen again when you queue for Egg Heist from your homeland,
  and catches a difficulty picked just before you start.

## 0.1.31

### New
- **Two-boss Interlink stages:** when the middle stage has two bosses one after the other, aLogs follows them as one
  run on one clock. The DPS window and the Dashboard show **Boss 1/2**, then **2/2**, and the run goes to your Battle
  History and the leaderboards under the stage's first boss, with both bosses' damage and each boss's part. Both
  bosses count toward the middle's 40 stars, and your best is kept for the stage, whichever boss the run ended on.
- **A warning when Windows can't read the game's text:** without Windows' English text recognition (OCR), result
  screens, boss names, Battle Data and the prep and Party screens can't be read, so runs aren't recorded or sent. The
  Dashboard and the DPS Meter page now say so, and **Install English OCR** adds it for you (Windows asks for admin
  permission). English added in Windows Settings while aLogs runs is picked up without restarting.

### Improved
- **Interlink time limit:** the run's clock is read off the game's timer as the fight starts (or from the Overtime
  offering on the Party screen), so with Overtime (4:00) a kill after 3:00 counts as a clear.
- **Player names:** names on the result and Battle Data screens are read as they appear on screen, and the name in
  your game menu, which links your character, is read by the same name reader.
- **Result screens:** the time and each player's stats are read with the game's own digits.
- **Battle Data:** the cards are counted on screen, so each number lands on its own card even when the text reader
  misses one.
- **Smoother and lighter:** the first read of a result, Party or Battle Data screen no longer holds the meter up for
  about a second, and the name reader uses far less memory.
- **The button over the game blinks less:** it now waits 0.75 s by default before hiding with the game's icons. If
  yours still blinks, pick a longer wait in General Settings › The button over the game.

### Fixed
- **Interlink HP bars:** the counter is read from ×21 down (×17 to ×21 were skipped), and damage follows the game's
  own bars, so an Interlink run's damage and DPS are right from its first bar.
- **Interlink fights** no longer start on a boss level misread as the bar fades in, which ended the fight a minute
  later and started it over.
- **Bosses above your Aniimo's level:** the game shows their level in red, which aLogs couldn't read, so the fight
  was never recorded. It's read now.
- **Battle Data:** each player's Avg DPS, BREAK, damage taken and healing are their own, also when the result screen
  missed a teammate (the players after them could take the next player's card, yours included).
- **You and your teammates in a run:** your row keeps your name and is marked as you, and no teammate is listed twice
  (with their Battle Data twice). The Party screen's read could take over a right one.
- **Teammates in a run:** a teammate whose name or stats on the result screen weren't read is no longer left out of
  the run, and their Battle Data goes with them.
- **One-character names:** a teammate whose name is a single letter or digit shows as it is, not blank or as another
  character, also when the Party screen misread it.
- **Text recognition in any English:** on a PC with English OCR other than US English (UK, Australia, India...), the
  meter starts and reads the game's screens. Before, it didn't start at all.
- **Ultrawide screens:** the boss bar is found at 3440×1440.
- **Warning titles** are easy to read in the Meadow theme and in a light Custom theme.

## 0.1.30

### New
- **A Leaderboards menu:** everything about the leaderboards, linking your character included, is in one place.
- **Holo-Battle Sim end:** after you press End Holo-Battle Sim at the exit gate, aLogs holds the Victory screen and
  reads every gizmo, then gives control straight back.

### Improved
- **A clearer DPS window:** your average DPS up top, then Last 5s, Team damage and Time, with the numbers lined up.
- **Ctrl+Alt+F12** gives you control back at any moment, as Ctrl+Shift+F12 does.
- **Egg Heist's settings** sit on the Sanctum Helper page.

### Fixed
- **HP labels** show on the boss bar again every fight.
- **Battle Data:** a downed teammate's card no longer drops the run's numbers.

## 0.1.29

### New
- **Korean names:** teammates with Korean (Hangul) names show on your runs as they are, not as blank or garbled
  letters.
- **A new text reader for player names:** names on the Party, result and Battle Data screens are read far more
  reliably. Scores, stars and Battle Data numbers are now matched against the game's own digits.

### Improved
- **Teammates keep one name:** a teammate read slightly differently on one run is still sent under their usual name.
- **Leaderboards rank players who run aLogs** and have claimed their character; other teammates are listed in the
  run.
- **HP labels:** the word HP takes the boss bar's colour, HP and BREAK have a thicker outline, and out in the world
  the labels line up with the end of the bar.
- **Opening aLogs while it's running** brings its window back from the tray.
- **Your character's link, profile numbers and online status** work whenever you're signed in, even with "Submit my
  records" off.
- **Report a problem** includes pictures of the boss bar when the meter loses track of it.

### Fixed
- **Scores:** a 1 read as a 7 (17,164 as 77,764) no longer reaches the leaderboards, and star ratings read right at
  every resolution.
- **Battle Data:** a 7-digit BREAK value no longer moves the card's other numbers up a row.
- **Overworld bosses** such as Alpha Bouldus and Alpha Minespine are found and followed again.
- **Holo-Battle Sim:** a win ends the fight on the Victory screen, so the meter hides and the run is read and sent.
- **Log reports:** their pictures arrive intact.
- **Lock the DPS window** shows as on when the window is locked.
- **Sanctum Helper's settings:** the key buttons show the new key, two quick Markers changes both stick, and errors
  stay until you close them.
- **Egg Heist's fade hold** works from its own switch and for as long as its setting allows.

## 0.1.28

### New
- **Sign in with Discord** from the sidebar, in a window of aLogs. Signed in, your account shows as a Discord button
  with a menu: your profile, your account, sign out.
- **aLogs updates itself:** a new version shows in the sidebar; **Install now** or **Next time aLogs opens**. Betas
  are opt-in (About › Updates › Get beta updates).
- **An on/off button in the game's icon row,** next to Chat, with a hotkey (Insert by default) or a controller combo.
  It turns the meter and Sanctum Helper off and on; each also has its own switch in the sidebar.
- **Holo-Battle Sim on the leaderboards:** after a win, your time, stage, difficulty and setup from the Victory
  screen go to that stage's board.
- **Interlink:** every run goes to your Battle History with its party, buffs and Battle Data, under the new 20 / 40
  / 20 star rules.
- **Egg Heist:** your matches and season rank reach the leaderboards.
- **Your profile:** your in-game photos (pick them or upload new ones automatically), collection progress, level and
  EXP, catches, and an Online / AFK / Offline status.
- **DPS window options** (DPS Meter › Overlay): spots for each mode, a dark background, a lock, and the result kept
  on screen after a kill ("Defeated <boss>").
- **"You're being attacked"** pops up over your other windows when you're hit while tabbed out.
- **Boss kill sound:** the game's kill sound dates the end of a world fight to the killing blow.
- **Report a problem** on the Dashboard: send your logs, a note and screenshots to the developers.
- **Sanctum Helper:** its map can sit over the game's minimap (experimental), and it knows the Whisperwake layouts.
- A **setup guide**, a **name** (aLogs: Aniiloger's Companion App) and a **new icon**.

### Improved
- **Screen capture rebuilt:** aLogs now watches the game on your graphics card, the way OBS does. Far less lag and
  stutter, especially at 4K and while streaming, and lighter between fights. It runs at a lower priority by default (General Settings › Performance).
- **Overlays in recordings:** the DPS window and Sanctum Helper's maps show in screenshots and recordings on Windows
  10 and 11 when you want them; pictures sent to the leaderboards stay the game alone.
- **A faster meter:** it finds boss bars and reads screens much faster, and most settings apply without restarting it.
- **New bosses right after a patch:** boss names and HP come from your own game files, including the Whisperwake
  update's new HP and BREAK formulas.
- **Sanctum Helper** keeps up with fast turns, uses far less memory, and works on 16:10 and ultrawide screens.
- Settings are organised in tabs, Updates moved to About, and closing aLogs is instant.

### Fixed
- **Fight times:** world fights start at the first hit and end at the kill, and BREAKs and ultimates no longer cut
  the clock short.
- **Reading the screen at every size:** the boss bar, the ×N counter and names read right from 720p to 4K, and a
  level like "Lv064" no longer reads as Lv 6.
- **Names:** short names, misread names and teammates' names are read right, and Battle Data cards carry each
  player's name.
- **Disk space:** the text reader no longer leaves files in Windows' Temp folder (up to 1.8 GB on one PC).
- **Controller blocking** could stop the keyboard, mouse and controllers after a restart.
- **Sign in again** right after cancelling now always opens the Discord window.

## 0.1.27

### New
- **Egg Heist matches:** the meter reads each match's end screen (escaped or failed, difficulty, time, Loot This
  Match, Total Defeats, chests today) and sends it to the new **Egg Heist › Matches** board, with the screen as
  proof. The Rank Info screen's Egg Emperor stars are read at every resolution now too.
- **Every screen at every common resolution:** results, prep screens, Challenge Stats, Battle Data and Egg Heist
  read the same at 720p, 1080p, 1440p and 4K (checked against real screenshots at each size).
- **Sign in with Discord, right in the app** (DPS Meter › Leaderboards & account): Discord's page opens in your normal
  browser, you approve, and aLogs is signed in. No more copying a desktop token from the website. The AniiLogs page
  inside the app is signed in with the same account automatically, and Sign out works from the app too.
- **AniiLogs inside the app:** a new AniiLogs page shows the website itself (Leaderboards, Map, Aniilog,
  Item-log, Team Builder and Profiles as tabs), always identical to aniilogs.github.io. Sign in there once and your
  marks sync with the site. Links that leave AniiLogs open in your browser.
- **Checklists per character:** map, Aniilog and Item-log progress is kept for each character (UID), so characters
  on different servers have their own. In the app it follows the character you're logged into; on the website you
  pick it in Settings › Linked characters. Each character starts from what you had tracked before.
- **Far less disk space:** the meter reads each screen's numbers into your records and only keeps a picture when it's
  needed (leaderboard proof, until it has been sent). Kept pictures are small JPEGs (~0.25 MB instead of ~5 MB),
  leftovers are cleared every hour, and the diagnostic captures are off by default. DPS Meter › Captures & logs ›
  Keep screenshots can keep them for 6 hours, 1 to 7 days, or for good.
- **Only your best runs go to the leaderboards,** once each: a run is sent when it beats one of your bests on that
  boss that week: score (most stars, then highest score), fastest clear, or your own Average DPS, BREAK, damage taken
  or healing from Battle Data. Every other run stays in your own records. The boards can rank by each of these.
- **Screenshots as proof:** with "Attach the result screenshot" on, a best run goes with its result screen and its
  Battle Data, each a small 1280×720 picture. Anyone can hover the picture icon next to your entry to see them
  (Summary and Battle Data tabs). Your PC keeps no copy once they're sent.
- **An on/off switch for the meter** (DPS Meter › Meter › Run the DPS meter), for when you only want
  Sanctum Helper or the AniiLogs pages.
- **A much smaller app:** Sanctum Helper now uses Microsoft's .NET Desktop Runtime (9 or newer) instead of carrying
  its own ~150 MB copy. The installer offers to install the runtime if it's missing, and so does the Sanctum
  Helper page.
- **Leaderboards by server:** records now say which game server they were played on (the app reads it from the
  game's settings, e.g. Aniimo-Americas), and the AniiLogs boards have a Server picker.

### Improved
- **Egg Heist: block from the fade to black** (Results, off by default, experimental): when a match ends, button
  presses (and your controller, if it's blocked too) are held back from the fade to black until the end screen is
  read, so a stray press can't skip it. Needs Sanctum Helper running.
- The AniiLogs page's **Profiles** tab opens your own profile directly, with a player search at the top.
- **The meter notices the boss bar almost instantly.** It checks the spot where bars appeared before ten times a
  second, which takes under a millisecond, so a fight starts on the bar's first frame. The full search (now about
  40 ms at any resolution, down from 155 ms at 1080p) only runs when a bar shows up somewhere new.
- **Interlink fights start the instant the bar appears:** the prep screen already said which boss it is, so the
  meter no longer waits to read the name above the bar (it still reads it, to double-check).
- **Controller blocking is built in.** The installer no longer installs HidHide. Results › Controller › Set up
  installs just its small driver (Windows asks for admin approval once), with no extra program, shortcut or
  Programs entry. Setup now also blocks the XInput side of Xbox-style controllers, which most games read.
  Uninstalling aLogs removes the driver again. The installer is about 8 MB smaller.
- **See that controller blocking works:** Results › Controller lists each connected controller by name (XInput or
  DirectInput). Press a button and its row lights up, so you know which controller is which. Each one has its own
  Block switch, and **Test blocking** hides them for a second to prove the game would lose them, then shows them
  again. Works with virtual controllers from reWASD too.
- Set up now repairs a HidHide install that never attached to your controllers (it looked installed but blocked
  nothing).

### Fixed
- The meter no longer mistakes a File Explorer folder (or anything else) called "Aniimo" for the game: the dashboard
  said "Game window found" with the game closed. It now only takes the game's own window.
- The AniiLogs page loads the website, and opening it no longer leaves an invisible layer that stopped tabs and
  buttons on the other pages from being clicked.
- **The dashboard no longer gets stuck on "Starting…"** and your character no longer looks reset after an update:
  the hourly screenshot cleanup could delete the meter's (empty) send-queue folder, which stopped its status
  updates. Right after the game starts, the dashboard now says it's waiting for the game log: your UID is read fresh each
  session (so it's always the character you're actually on), and your saved name follows the moment it appears.
- Fixed an occasional "int too long to convert" error when capturing the game window.
- **No more endless ".NET" prompts.** Updating could leave pieces of an older Sanctum Helper behind, which made
  Windows ask you to install .NET every time it started. The installer now replaces the bundled programs cleanly,
  closes Sanctum Helper before updating, and counts any .NET Desktop Runtime 9 or newer (including .NET 10) as
  already installed.
- **No more wrong or misread boss names on the boards.** In Interlink the meter only matches this week's three
  bosses and always uses their real names, so "Tucking" or "Omega Tuckin8" become Omega Tucking. A run only goes to
  the leaderboards when the game's own log confirms you were in an Interlink scene. Fights in the open world are
  never counted as Interlink, and the meter remembers the scene for all three bosses of a visit, even if it started
  partway through.
- The note over the result screen no longer lingers in the old spot for a second when Battle Data opens or the
  screen closes: it disappears as soon as the screen changes and comes back in the right place.

## 0.1.26

### New
- **Proof of your character:** when the app reads your name in the game menu (Esc or Start), it sends that part of
  the menu (your picture, name and UID) to AniiLogs as proof. Proven characters can't be claimed by anyone else.
- **Disputes:** if another account proved your UID first, DPS Meter › Leaderboards & account offers to send a
  dispute with your proof, for a developer to check.
- **Your whole team on the boards:** runs now say which party members are real players and which are AI, so every
  real teammate gets their own leaderboard row. When two app users send the same run, each one's UID is recorded
  on the other's run.

### Fixed
- The party on the prep screen is read wherever it sits (it moves with the boss's challenge text), all four slots
  are recognized (3P and 4P were missed), and your own slot is found by your green name, leader or not.
- Teammates' names are read the same way on every screen, so one player never shows under two spellings.
- In Interlink, a boss name read without "Omega" could be taken for the open-world Alpha of the same name, with
  wrong HP. Only this week's Interlink bosses are considered now, and a far-off HP reading is never saved.

## 0.1.25

### New
- **Your name from the game menu:** opening the menu (Esc or Start) shows your name with your UID under it. The app
  reads it there, checks the UID is yours, and from then on uses that name, correcting any earlier guess.

### Fixed
- In someone else's party (when you aren't 1P), the app could take another player's name as yours and
  link it to your account. It now only saves your name when it's sure: your saved name is on the result screen,
  or everyone else in the party was AI.

## 0.1.24

### New
- **Themes:** General Settings has a new Themes tab with the AniiLogs website's themes (Night, Meadow,
  Emberpup, Pawney) and Custom colors. It changes the app window only; the overlay in the game stays the same.
- **Update notice:** when a new version is out, About gets a dot in the sidebar and an Update button next to the
  patch notes that opens the download page.
- **Patch notes stay current:** About shows the last five releases straight from GitHub, so you can read what's
  new before you update. Each one opens when you click it. If your version is older than all of them, a sixth
  entry says how far behind you are.

### Fixed
- Your character name could show as "Name appears after your first result screen" after an update or restart
  until you finished another fight. The saved name now comes back as soon as the game is running.

## 0.1.23

### New
- **Patch notes in the app:** About now shows what changed in the last five updates.

### Improved
- The installer shows which version you're installing, in its title and on every page.
- Clearer wording across the app: every option now says plainly what it does, and outdated descriptions (where the
  DPS window sits, which HP labels show) match the current meter.
- The notes over the result and Battle Data screens are shorter: the boss, score, stars and time, and the game's
  team DPS next to the meter's.

## 0.1.22

### Improved
- **Interlink clears now follow the game's rules.** A run counts as a clear when it reaches 15 stars or more and the
  leader ends it early. Its time is your clear time on the AniiLogs boss boards.
- Boss boards on the site rank by stars, then score, then fastest clear.

### Fixed
- A run the leader quit early (for example at 0 stars) was sent as a kill, so a 0:23 "fastest kill" could show
  on the boards. Those runs no longer count as clears, and the site hides the ones already sent.
- Late in an Interlink fight, once the xN box next to the HP bar disappears, the meter could misread how much HP
  was left. It now keeps reading the bar correctly to the end.

## 0.1.21

The first public release.

### New
- **Boss DPS meter** in the game's own font, under the stars and timer in Interlink and under your quest list out in
  the world: team DPS, the last five seconds and team damage, with the boss's HP left on its bar.
- **BREAK tracking:** break points left, how fast your team drains the gauge, and how many breaks you landed.
- **Results kept for you:** every result screen and Battle Data screen is saved with its numbers. The app can open
  View Battle Data for you.
- **Leaderboards (opt in):** your Interlink scores, stars and clear times go to the AniiLogs leaderboards under your
  in-game name. AI teammates are marked. Each week's bosses are read from your game files, so new weeks appear on
  their own.
- **Sanctum Helper** (by sargeeva) built in, with its options on their own page.
- **DPS Meter page** with tabs for the meter and overlay, results, captures and logs, and leaderboards and account.
