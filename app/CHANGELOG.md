# aLogs — patch notes

Each `## x.y.z` section becomes that version's GitHub Release notes (`cargo xtask release`). Write for players: what
changed for them, not how it was done. Group under the headings that apply: **New**, **Improved**, **Fixed**.
The same sections in the app's other languages are in `changelog/<language>.md` (docs/languages.md); this file stays
the English source, and the GitHub Release notes are English.

## 0.1.56

### New
- **Five more lists tick your checklist:** My Collections has two parts now, “My Aniimo” and “My Collectibles”, and there a tab each for your Home Index, Badges, Profile (avatars, frames, titles and cards), the Display Case of Operation: Egg Heist, and Appearance (clothes, accessories and hairstyles). aLogs opens the list in the game, goes through it and ticks what you have. It only looks: nothing is claimed, put on or moved. For the Home Index you have to be in your Homeland.
- **One button for everything:** “Go through everything”, at the right end of the tabs on My Collections, goes through your Battle Parties, Aniilog, Journal and all five lists one after the other. aLogs brings the game to the front by itself and stops as soon as you move the mouse.
- **What is new ticks itself:** when the game says “Home Index Unlocked” in your Homeland, or “Badge Obtained” anywhere, aLogs ticks that thing on your checklist at once. There is no need to go through the lists again.

## 0.1.55

### New
- **Your Journey Journal ticks your checklist:** on My Collections, open “Journal”, press “Go through my Journal” and switch to the game. aLogs opens the Journal, reads Writings, Landscapes and Curio, and ticks every page you have found.
- **Last Strike in Interlink:** aLogs reads who landed the last hit and sends it with your run, and the leaderboards show it beside that player. In a run with two bosses, it can be two players.

### Improved
- **My Aniimo is now called My Collections** and has tabs at the top: Battle Parties, Aniilog, Journal and Sim Teams.
- **Bosses in the open world:** when aLogs doesn't hear the kill sound, it now works out the end of the fight half a second more precisely.

### Fixed
- **The picture of Battle Data** shows the whole Last Strike stamp. Its top used to be cut off.

## 0.1.54

### New
- **Diagnostic mode for plug-ins** (General Settings › Performance › Diagnostics): with it on, “Report a problem” also sends the AniiLogs plug-ins' logs and settings and a few pictures of what they saw, so that a problem with a plug-in can be found. It's off at first. Sanctum Helper's log used to go with every report; now it only does with this on.

### Fixed
- **Skills are read by their names.** aLogs used to go by their pictures, and some Aniimo have two skills that look alike: one of those stayed empty in the Team Builder. (In Chinese, Japanese, Korean and Thai, the picture and the element's sign under it decide.)
- **My Aniimo and the Team Builder say the same** about what hasn't been read yet, “Update my Battle Parties” opens those Aniimo again, and one that isn't “Perfect” no longer counts as not read.
- **Two of the same Aniimo both stay in the list,** even with almost the same CP. Until now, the one you looked at last could take the place of the other.

## 0.1.53

### New
- **Your Battle Parties fill the Team Builder by themselves:** on My Aniimo, press “Go through my Battle Parties” and switch to the game. aLogs opens each of your parties and clicks every Aniimo in them, so the Team Builder on AniiLogs can import all your builds. At the end, the party you had before is deployed again. After that, the button says “Update my Battle Parties” and only opens the ones where an Aniimo or its CP changed. It uses your mouse, and stops as soon as you move it.

### Improved
- **Any Aniimo from your storage can go there too:** choose it in the game and open its first tab (stats) and its second tab (skills), in any order. aLogs adds it, or updates it if you trained it or changed a skill or its held item since.
- **On another PC,** aLogs gets your Battle Parties and Aniimo from your account and goes on from there. Before, the first list from a new PC replaced the other one.
- **The buttons on My Aniimo that use your mouse** only work while the game is running.
- **Sparkling goes by its type:** aLogs ticks Sparkling on your checklist as soon as it knows one of the Aniimo’s types. An Aniilog picture only tells Dazzling and Shadow; “Go through my Aniilogs” reads every type. The rows under “Aniilog pictures” now count those too.

### Fixed
- **Interlink with the game in a language other than English:** AI teammates no longer count as players. A solo run used to stand among the teams of four.

## 0.1.52

### New
- **Your Sparkling types tick your checklist:** on My Aniimo, press “Go through my Aniilogs” and switch to the game. aLogs opens your Aniilogs, goes through every Aniimo you have caught and ticks each Sparkling type you own: Type I to X, Dazzling and Shadow. It uses your mouse, and stops as soon as you move it. It only adds ticks and never takes one away.
- **My Aniimo,** a page of its own in the sidebar: aLogs reads your Battle Parties and your Aniimo's builds while you look at them in the game, and the Team Builder on AniiLogs can import them with their stats, potential, personality, skills and held items. Only you can see them there. What aLogs isn't sure of stays blank. The page says what to open in the game, and you can turn the sending off there.
- **Your Aniilog ticks your checklist:** in the game, go to Aniilog › Overview › Form Mode and press the share button at the bottom right, once for each Aniilog. aLogs finds the picture, also one you shared before, and ticks the forms you have caught on your AniiLogs checklist. It never takes a tick away, and the picture stays on your PC.

### Improved
- **The bottom of the sidebar always shows:** with many plug-ins their list scrolls, and the update notice, the status line and your account stay in sight.
- **Moving avatar frames** show on your AniiLogs profile now too. Open your Profile in the game for a few seconds.

### Fixed
- **Holo-Battle Sim: a lost run no longer counts as a win** when aLogs couldn't read the title on the end screen.
- **Style Points on your AniiLogs profile** no longer lose their last digit.
- **Egg Heist matches always count for the season they were played in.** Many were sent without one and were missing from that season's boards.
- **Every Egg Heist match keeps how it ended,** also when one of the game's messages covers the end screen's title.
- **Interlink: a run the leader ended early no longer counts as a clear** when aLogs missed the game's short message about it.
- **With the game in a language other than English:** one misread letter no longer puts a Holo-Battle Sim run on another element's board, a rank read only in part no longer makes you an Egg Heist Master, and times and egg counts of 100 or more no longer get lost.

## 0.1.50

### New
- **Run History,** a page of its own in the sidebar: aLogs keeps your Interlink fights and Holo-Battle Sim runs on your PC, cleared or not, with the time, the numbers, your team and pictures of the results. It works without a sign-in and with the leaderboards off, and nothing in it is ever sent. Runs aLogs still has from before are added. Under **Options** you choose what is kept, in which folder, and for how long (always, unless you choose a number of days).
- **Get your runs from AniiLogs:** Run History can copy your runs and their pictures from your AniiLogs account to your PC: all of them, or only those since the season began, of the last days or between two dates. It asks the first time you open the page; later you find it under **Options**.
- **Your own order in the sidebar:** drag its entries to where you want them, in General Settings › Themes › Sidebar. The plug-ins on the Dashboard follow.
- **Plug-ins that open an app of their own** can fill the whole page now, and a light in the sidebar shows whether that app is running.

### Fixed
- **aLogs' settings no longer get lost:** if their file couldn't be read for a moment, the next change could replace all of it with that one setting. Now the file stays as it is.
- **A setting changed twice in a row keeps the second choice:** while the first change was still being saved, the second was forgotten and the first came back.
- **Interlink: the highlight "Least Hits Taken"** was read as "Most Hits Taken", its opposite. Now it's right in every language of the game.

## 0.1.49

### New
- **Choose how notices move,** in General Settings › Notifications: how they come in and how they go, such as fading or sliding from or to any side, how long that takes and how long they stay. It goes for every plug-in's notices, and a small preview plays what you picked.

### Improved
- **Checklists and Guides are tabs on the AniiLogs page now.** The tabs come from the site itself, so a section added there shows up without an update of aLogs.
- **Nothing covers the AniiLogs page any more:** the bell, **Open in browser**, the language and Settings are at the end of the tabs. They used to float over the page's own buttons.

### Fixed
- **AniiLogs stays on the page you had open** when your theme, language or character changes. It used to go back to the tab you last clicked, and a new theme only showed with the next tab.

## 0.1.48

### New
- **A switch for the Tide Pearl Altars** on Sanctum Helper's maps, in Sanctum Helper › Markers › Objectives. Needs Sanctum Helper 1.0.32 or newer.

### Improved
- **Automation is on in a new install:** once you send your records to the leaderboards, aLogs collects their proof by itself, such as an Interlink run's Battle Data. You can turn it off in Leaderboards › Automation. If you already have aLogs, your setting stays as it is.
- **Your avatar frame and badges on your AniiLogs profile:** open your Profile in the game for a few seconds, and aLogs reads your avatar frame and the four badges you show. Anything it isn't sure of is left out.
- **Holo-Battle Sim teams keep each Aniimo's form:** **Import from game** in the Team Builder now brings in a Regional Form or Prismana Form as what it is, not as the Basic Form.

### Fixed
- **Windows 10: overlays stay out of recordings and screenshots when you switch them off there:** the setting had no effect on Windows 10. The HP labels follow it now too.
- **Level and EXP on your AniiLogs profile:** aLogs didn't recognize the game's EXP card with the game in German, Spanish, French, Portuguese, Russian, Japanese, Korean or Chinese, so the two were never updated there. Now they are.
- **Photos: one the site turns down no longer stops the others:** if you upload several and one can't go up, for example because its character is linked to another account, the rest still do.
- **Run clips with the game on a second screen:** aLogs took the screen's place on the desktop for part of the game's size, so a 4K clip could have four times the pixels it needs and a smaller one half its sharpness. Now the size is right on every screen.
- **"You're being attacked" in windows taller than 16:9,** such as 1920 x 1200 and 2560 x 1600: aLogs looked for your HP bar a little too high there, so the alert most likely never came.
- **Interlink: the boss is recognized on the screen before the fight again:** Season 2 changed that screen and aLogs couldn't read it, so a fight could start a little late.
- **Interlink: a player's main Aniimo no longer goes missing:** after a garbled name or a blank last look at your party, a run could be sent without one player's main Aniimo.

## 0.1.47

### New
- **A switch for the Lucky Pouchwisp's possible spots** on Sanctum Helper's maps, in Sanctum Helper › Markers › Objectives. Needs Sanctum Helper 1.0.27 or newer.

### Improved
- **An official update shows just its version,** such as "aLogs 0.1.47", without an internal build number after it. A beta still says which beta it is.

### Fixed
- **Holo-Battle Sim: the level on the Training Details screen is read again:** the game writes it differently since Season 2, so the Team Builder's **Import from game** got no teams and runs went without the level picked.
- **Needless processor use with some game windows:** with one wider than 3840 or taller than 2160 pixels, or on Windows 10 one hanging over the edge of the screen, aLogs could keep most of a processor core busy for nothing.
- **Game windows bigger than 4K:** with one wider than 3840 or taller than 2160 pixels, such as 5120 x 1440, aLogs and its plug-ins saw nothing of the game. Now they do.
- **Ultrawide screens (21:9):** at 2560 x 1080 and 3440 x 1440, aLogs missed what the game shows at the left and right edges of the screen: Profiles and player cards, your Party before a battle, Egg Heist's end screen and Rank Info, the Sim's Training Details, and your team's portraits and skills in a fight. It now reads them there too, and the aLogs button shows beside the game's Chat icon. On even wider screens, such as 32:9, it may still miss some of this.
- **The "You're being attacked" alert:** after it had shown once, an invisible window as big as the game stayed over it until aLogs closed. Now it goes away with the alert.
- **Interlink: fights with two bosses start on time even after a long wait:** if the team stayed more than three minutes on the screen before the fight, which names both bosses, aLogs didn't recognize it and started the fight a little late.
- **Interlink: Alpha Jartillary's DPS and HP:** from 9 stars on this boss splits in two, and aLogs didn't count its twin's part of the damage, then took the boss for one with more HP. Now the DPS comes close to the game's own, and the HP on the boss bar is right.
- **Interlink: Alpha Blazen's and Alpha Rookey's DPS and HP:** the game's files still list these two with their old, much lower HP, so aLogs showed less than half of the team's real DPS. Now both numbers are close to the game's own.
- **"You're being attacked" only when you are:** most of these alerts came from a misread HP number, such as 15,395 read as 1,595. Now the length of your HP bar has to agree with the number. You can also turn the alert off: DPS meter › Overlay › "You're being attacked" alert.
- **DPS meter: menus and scenery are no longer taken for a boss bar:** the meter now looks for the bar only at the height where the game shows it, which also makes each search about three times faster.

## 0.1.46

### New
- **A Git Source link for each plug-in** in General Settings › Plug-ins, next to its version. **Details** (it was Settings) now says what the plug-in does and what it can do, above its options.

### Improved
- **A plug-in's page has aLogs' own background,** in every theme, so its cards stand out instead of blending in.

### Fixed
- **CP on the Party screen in Russian, Spanish and Portuguese:** the game's December 24 update put invisible marks into its texts, and aLogs could no longer find those languages' word for "CP:".
- **BREAK of Interlink and Sanctum bosses:** aLogs still used the gauge sizes from before Season 2.

## 0.1.45

### New
- **Sanctum Helper's maps from your own game, at the press of a button:** Sanctum Helper › General has **Build maps**. It has Sanctum Helper read every Lost Sanctum and the island from the game installed on your PC, at full speed, and stops when it's done. A line under it says how far it is, and then what was built; the button is **Rebuild maps** from then on. Sanctum Helper also does this by itself, in the background, after a game update. Needs Sanctum Helper 1.0.24 or newer.

### Improved
- **aLogs uses the whole window:** in a big window or full screen, the cards on every page sit side by side instead of in one narrow column, and text, buttons and pictures grow with the window.
- **A Dashboard that shows every plug-in:** what each one does and whether it's on. Click one to open it.
- **A shorter About page:** **Check for updates** and the last three patch notes come first. The long explanation of Windows 10's screen capture opens only when you want it.
- **A plug-in's own page follows your theme,** if the plug-in supports it. It fills the window and has one scroll bar instead of two.
- **Sanctum Helper leaves the sidebar when your aLogs doesn't have it,** instead of saying "Not in this build".

## 0.1.44

### New
- **New AniiLogs plug-ins show up by themselves:** a plug-in AniiLogs publishes now appears in General Settings › Plug-ins › **Approved plug-ins** as soon as it's out, ready to install, and updates like the others.
- **Patch notes for each plug-in:** press **Patch notes** on a plug-in's row in General Settings › Plug-ins to see what changed in each version. When an update is out, its notes are there before you install it.
- **Sharing a PC? Each game account now has its own sign-in:** when someone else logs in to Aniimo on your PC, aLogs switches to their name and Discord sign-in by itself, and back again for you. Runs, ranks and photos only ever go to the account that was played. Nothing is sent for a game account until you choose a sign-in for it, in General Settings › **Account**, where you can also sign everyone out or remove an account from the PC. If aLogs has seen several game accounts on your PC, choose a sign-in for each one once after this update. You can also look at another account on the PC by hand, or turn the automatic switch off. And when the game shows a new name for you, aLogs asks whether you changed it.

### Improved
- **The controller hotkey leaves other combinations alone:** with the aLogs on/off hotkey set to one button, such as Xbox, pressing it while you hold LB, RB, LT or RT no longer switches aLogs, so a plug-in can use LB + Xbox. A hotkey that includes one of them works as before.
- **Controller hotkeys show the buttons' icons:** the aLogs on/off hotkey now shows as button icons under its button over the game and in General Settings, instead of names like RB+Xbox. The icons come from Steam on your PC; without Steam you see the names as before.
- **LB + Xbox can't be chosen as the controller hotkey:** it opens Steam's menu. If it's your hotkey now, it stays until you choose another.
- **Less memory while you play:** the pictures aLogs takes of the game could take up several hundred MB at 4K. It now keeps only the few it needs, and frees them when nothing is reading the screen.
- **Lines between options:** in every card with more than one option, a line now separates them, so it's easier to see which text and buttons belong together.

## 0.1.43

### Fixed
- **Plug-in updates show without a restart:** after a plug-in updated, aLogs kept showing its old page and old settings tab until you restarted aLogs. Now the new ones show right away.

## 0.1.42

### New
- **Plug-ins in two tabs:** General Settings › Plug-ins now has **Your plug-ins**, every plug-in you have with its on/off switch, its settings and its updates, and **Approved plug-ins**, every one AniiLogs has approved, with **Install** to add it to your aLogs.
- **A plug-in's switch under Your plug-ins turns it off completely:** it doesn't run and it leaves the sidebar, until you switch it back on there. The sidebar's switches, the button over the game and its hotkey only pause the plug-ins that are on.
- **Plug-ins can keep your checklist in step:** signed in, a pin you mark as collected in a plug-in is ticked in your checklist on the website, and the other way round. Overworld Map, a live map of the world you're in (Approved plug-ins), is the first to use it.
- **The aLogs on/off hotkey answers at once:** a new notice over the game now shows right away under the one still up, and scrolls up when that one is gone. The hotkey's own notice never waits.

### Fixed
- **The aLogs on/off hotkey brings everything back:** a plug-in it had turned off could stay off for good after a few presses (Aniimo Outings did).
- **Interlink: the numbers stay with the right player when someone leaves early:** Battle Data then shows fewer cards than the party had, and aLogs gave them to the wrong players. It now goes by the name on each card.
- **Your Profile:** when your name wasn't on the screen yet as the page slid in, aLogs dropped everything it was reading at that moment. It now just looks again.

## 0.1.41

### Fixed
- **Interlink: a run your team leader ends early is never taken for a boss kill:** when another message was on screen at the same moment, aLogs missed the game's notice and the run went out as a kill.
- **Interlink: your numbers stay with your name:** when a name on the result screen couldn't be read yet, aLogs filled it in from the Party screen, which can list the players in another order. It now looks again, and leaves a name empty rather than guess when the order differs.

## 0.1.40

### New
- **aLogs in your language:** the app, everything it shows over the game, Sanctum Helper's maps and notices, the tray, the update windows, the installer and these patch notes, in all 13 of the game's languages. **Use the game's language** (General Settings › General, on by default) follows the language you picked in Aniimo, and changes with it when you change it there. Turn it off to pick a language yourself; signed in, that is your AniiLogs account's language, the same as the website's, so changing it in either changes both. The game's own names use the game's wording in that language.
- **The game's screens are read in every language:** with Aniimo in any of its 13 languages, aLogs now reads its screens (boss bar, result screens, Battle Data, Holo-Battle Sim, Egg Heist, your Profile) in that language, with the game's own words, so your runs are recorded and sent whatever language you play in. Nothing to install: where Windows has no text recognition for the language (Thai, or Chinese, Japanese, Korean and Russian without their Windows OCR), aLogs reads it with its own built-in text reader. Player names are also read in Chinese, Japanese and Thai letters.
- **When the game runs as administrator,** the Dashboard and the Sanctum Helper page say so: Windows then keeps Sanctum Helper's hold key and controller button and aLogs' automatic presses from reaching the game. Start the game normally, or press **Let aLogs reach the game**: after one Windows admin prompt, the meter and Sanctum Helper run as administrator until the game closes (the aLogs window never does). With aLogs itself run as administrator, all of it reaches the game already, so nothing is asked.
- **General Settings › Account:** your AniiLogs account in one place: sign in and out, your linked character, who can see your profile (Public, Custom or Private), the name the site shows you by, who can see My runs, being found by your display name or in search engines, and Show my online status. They're kept with your account, so the website's Edit profile and aLogs always match. (They were under Leaderboards › Account and on the website only.)
- **Plug-ins:** aLogs can now run plug-ins made outside it, once AniiLogs has looked at them and approved them. General Settings › Plug-ins lists every approved plug-in, and **Install** adds one with one click. Each gets its own place in the sidebar, with its own switch and page and its version under its name. When its maker releases a new version, **Update available** shows there within about 15 minutes (also with aLogs minimized or in the tray, and at once when you check for updates); one click installs it, without restarting aLogs. A version AniiLogs withdraws stops running. In General Settings › Plug-ins, every plug-in, installed or not, is one row, with **Install** or **Update** right beside its name.
- **Sanctum Helper is now a plug-in:** it comes from its own releases (github.com/AniiLogs/SanctumHelper) and updates on its own, new Sanctum maps included, between aLogs updates.
- **Developer mode, for plug-in makers:** start aLogs with `--dev-plugins` to also run your own unsigned plug-in from `%LOCALAPPDATA%\aLogs\plugins-dev`, open the plug-ins folder from General Settings › Plug-ins, and turn any plug-in off completely until you turn it back on. A banner says it's on, and nothing is sent to the leaderboards until aLogs starts normally again.
- **aLogs' version beside its name in the sidebar:** "v0.1.40", or with the beta number in amber on a beta ("v0.1.40 B14").
- **Aniimo Outings, a new plug-in, comes with aLogs and is on:** it reads the Trip Rewards screen when your Aniimo come back from an Outing and sends what they brought to AniiLogs for drop charts. It has no place in the sidebar: switch it off in General Settings › Plug-ins if you don't want it; it stays off.
- **Read the game's saved data on this PC:** a new switch in General Settings › Account. While the game runs, aLogs reads what the game saves on this PC for the character you're playing, so plug-ins can check what they read from the screen (Aniimo Outings uses it for what your outings brought back). It never leaves this PC and is deleted when the game closes.
- **Plug-ins can update themselves:** tick **Auto update** on a plug-in's row in General Settings › Plug-ins, and aLogs installs each new approved version by itself and restarts the plug-in, only between runs, never in the middle of one (also with aLogs minimized or in the tray). A notice says when it's done. It's off unless you tick it.
- **Sanctum Helper's live map in a browser:** **Open the live map** on the Sanctum Helper page shows the whole Sanctum map with you on it in your browser, to put on another monitor; zoom, pan, fit it, or let it follow you. Under Sanctum Helper › General, **Other devices on my network** lets a phone or tablet on the same network open it too, with a private address to copy. It draws nothing while no page is open.
- **aLogs learns your Aniimo for the Holo-Battle Sim:** while a Sim trial's Training Details screen is open, aLogs matches its team's portraits with the team the game keeps on this PC, and remembers which of your Aniimo each one is. Which Aniimo is which stays on this PC. With sending to the leaderboards on, your Sim teams go to your AniiLogs account as species, for **Import from game** in the website's Team Builder.
- **Copy the link to my run:** turn it on in Leaderboards › Sending (off by default), and each time one of your runs is on the leaderboards, its link goes on your clipboard, ready to paste into Discord. The run's notice says **Link copied**.

### Improved
- **Teammates are credited from their Profile:** when you open another player's Profile in the game (from chat, your friend list or Say Hello), aLogs sends the name and UID it shows to AniiLogs, so that player's seat in your runs can go to their account. Only with your character linked; nothing is sent from files.
- **Sanctum Helper's diagnostic pictures go with Report a problem:** with **Save screenshots when matching fails** on (Sanctum Helper › Detection › Troubleshooting), a report carries the newest of them. Once it's sent they're deleted, and a zip of them is kept in aLogs' folder for as long as you choose (7 to 90 days, or always).
- **…and from their player card:** the card that opens when you Say hello to a player (or click one) counts too, so you no longer need to open their Profile. Only out in the world, and never a UID whose end the card cuts off.
- **Ready for Aniimo's Season 2 update (10 Dec):** the meter and the leaderboards know the new and changed bosses, the Interlink weeks run to 18 January, and Sanctum Helper has maps for the new Sanctum layouts.
- **A tip for instant Sanctum maps:** with the game's Settings › Display › Baked Global Illumination off, the Sanctum Helper page suggests turning it on. The game then says which Sanctum it loads, and Sanctum Helper shows its map at once instead of waiting to recognise your minimap.
- **Sanctum Helper tells lookalike Sanctums apart more safely:** where two layouts look alike from your minimap, it compares the parts where their maps differ, and waits instead of guessing while two still fit what you've explored.
- **Report a problem sends the game's own area-loading lines** from its log, so a Sanctum that was named wrong can be checked against what the game loaded.
- **Your controls come back as soon as aLogs has captured the screen:** in Egg Heist, Interlink and the Holo-Battle Sim, aLogs holds your controls only until the screen is read and its screenshots are kept; sending happens in the background. On Egg Heist's rank screen they come back after 15 s at most, and the screen is still read and sent.
- **Everything aLogs shows is now in your language,** including messages from the AniiLogs server (signing in, profile photos, Report a problem, the leaderboards' line on the Dashboard), Sanctum Helper's map labels, compass and key names, the plug-ins' descriptions and the installer's language box.
- **Up to date with the game's 11 Dec update (build 4168523):** the renamed bosses (Alpha Thunderstorm Turbo, Alpha Jartillary) and the new names the game added are known in all 13 languages, so the meter and the leaderboards show them as the game does.
- **Plug-ins run only when they're needed:** each plug-in says when it runs: with the game, only while its page is open in aLogs, or all the time. One you aren't using costs your PC nothing.

### Fixed
- **Holo-Battle Sim: the style shown is the one you ended with:** aLogs reads your alpha on the Victory screen, and each alpha belongs to one style. It used to go by your first Core, so a Valor run could show as Energy.
- **Holo-Battle Sim: every gizmo is read at the end:** aLogs scrolls through the whole Gizmo list on the result screen instead of stopping after a second or two, so your run is sent with all its gizmos. A Core upgraded to Final counts in full.
- **Holo-Battle Sim: the Redeem Alert at the exit gate is yours to answer:** when the game asks whether you want to leave without exchanging your items, aLogs gives your controls back until you've answered, instead of holding them for 8 seconds.
- **Sanctum Helper's Layout browser shows every layout with the game closed:** it showed a broken picture for each one unless Aniimo was running.
- **Europe server: Sanctum Helper sees your Egg Heist runs.** The Europe server names its game servers differently from Americas and Asia-Pacific, so aLogs never knew you were in a match there.
- **Link character works when aLogs started before you logged in,** and the app shows when your Profile is being read.
- **Egg Heist matches send their clips again:** since the game's 11 Dec update, some meters sent no clips with an Egg Heist match.
- **Holo-Battle Sim: opening a reward chest next to the exit gate no longer holds your inputs for 8 seconds.**
- **Holo-Battle Sim: the Gizmo screen reads every gizmo again since Season 2** (it read only some of them).
- **Holo-Battle Sim: your controller no longer reaches the game while aLogs reads the Gizmo screen.**
- **Interlink runs carry their Party picture again** (the Party screen is titled Team since Season 2).
- **Holo-Battle Sim: a run no longer goes out with none of its gizmos read** when the Gizmo screen's title is misread for a moment, and the "Reading your gizmos" notice no longer shows after your controls are back.
- **The button over the game shows your controller button whenever you play with a controller:** it follows the last thing you used, controller or keyboard and mouse, also while the game hides its icons, and with only a controller button set it always shows it. It was blank there.
- **Egg Heist: matches and season standings since 10 December count for Season 2:** aLogs still filed them under Season 1.

## 0.1.39

### New
- **Your support skill uses are counted:** aLogs counts how often you use your three support Aniimo's Core skills and your Ultimate in an Interlink fight, and sends the counts with the run.
- **Open Player.log folder:** a button on the Dashboard that opens the folder of the game's own log.
- **Your ping, in General Settings › Network:** aLogs measures your ping to the game's server every few seconds while the tab is open, and shows how long the game took to connect to each area's own server (shared world, your own world, dungeons).
- **Your ping on the game (Network › Show my ping on the game, on by default):** bottom left, drawn the way the game draws your UID bottom right. The Network tab also names the server region and the servers being pinged.

### Improved
- **Holo-Battle Sim runs say which form each Aniimo was in,** read from its card on the Victory screen.
- **Only runs go to the Interlink leaderboards:** your best from the game's menu stays in your own score log, and is sent only when the site counts menu scores for your account.
- **Lighter on your PC during an Egg Heist match:** while no screen is up, aLogs looks at the top of the game's picture, where a boss bar and the end screen's title show, and reads that title a few times a second. It used to copy the whole window on every look and read every text box each time. The end screen is still held the moment it shows, then read and sent.
- **Sanctum Helper is lighter on your PC in an Egg Heist run:** it looks at the minimap 30 times a second (60 before) and draws its map up to 30 times a second (60 before), and working out where you are takes a quarter to a little over half of the time it did, depending on the map (still about 15 times a second). The arrow, the view cone and the map move in steps of 1/30 s.
- **The Performance option "Corner map redraws while you move" is gone:** it changed nothing, both of its choices drew the map the same way.
- **Egg Heist: the Dashboard says a match you got out of was "extracted",** the game's own word (it said "escaped").

### Fixed
- **The leader's Special Offering is read even while the characters behind the Party screen move,** and read again after the seats change.
- **Egg Heist loot of a million or more is read (up to 999,999,999):** a seven-digit loot was cut off at its last digit, so the match was sent without its loot and didn't show on the loot board.
- **Holo-Battle Sim: the MVP is never left out of the team,** even when another Aniimo looks a lot like it: the MVP card is matched against the party from the Training Details screen.

## 0.1.38

### Improved
- **aLogs rests completely while Aniimo isn't running:** no keyboard or mouse watching and nothing over your screen; the meter and Sanctum Helper start with the game and stop a minute after it closes. Anything not yet sent goes the next time you play.
- **Controller blocking is gone:** it couldn't stop a running game, and aLogs holds the game's controller another way. aLogs removes its old driver once, with one Windows prompt; if you say Not now, General Settings keeps a button for it.

## 0.1.37

### New
- **Breaks on your Interlink runs:** each run sends how many times the boss was broken, and the run view on the site shows it. Runs you sent before get theirs once, from your saved fight logs.
- **Cyrillic names** show as they are on the result, Battle Data, Party, menu and Profile screens, not as Latin look-alike letters.
- **Your seat is linked even when the result screen went by too fast:** aLogs tells the site you were in the run (seat and name only), so a team-mate's copy links you.
- **A Performance tab in General Settings:** the options that make aLogs lighter or finer sit together under one main switch, off by default. Priority and the meter's fight read rate moved here.
- **Diagnostics (Performance › Diagnostics, off by default):** if aLogs seems to slow your PC, turn it on and send a report; the log then says how much each part of aLogs uses.
- **A size limit for the meter's pictures** (Captures & logs › Size limit, 1 GB): the oldest go first, never a record waiting to be sent, your proofs or fight logs.

### Improved
- **The DPS meter reads the boss bar sooner and more truly:** a fight counts from the bar's first sight, the HP % shows at once, under the bar, and a mark on the bar is no longer taken for its end.
- **No yellow border in menus on Windows 10:** it only shows for the few seconds aLogs records a run, or while a window covers the game.
- **No stutter while another window is focused (Windows 10).**
- **A smaller download, no .NET:** the meter and Sanctum Helper are rebuilt; the download is about 46 MB instead of 80, and Sanctum Helper no longer needs Microsoft's .NET runtime.
- **A new first install:** a small aLogs window with a desktop-shortcut and start-with-Windows choice, instead of Windows' installer pages.
- **Lighter on your PC, with the same readings:** faster boss HP and counter reads, a cheaper screen-change check, work that had nothing to do now rests, and fewer pictures are kept unless Save test pictures is on.
- **Runs are sent sooner:** an Interlink run goes as soon as its result screen is read (it used to wait up to 45 s for Battle Data), and Battle Data or a corrected read is added to it afterwards.
- **Names are read side by side** in Latin, Korean and Cyrillic, about half a second a screen.
- **Egg Heist is sent like Interlink and Holo-Battle Sim:** your controls are held from the end screen until the match and your rank are sent, then given back at once. Ctrl+F12 always takes control back.
- **A notice stays up while aLogs has your controls**, and you get them back at once when the leaderboards can't be reached (everything saved is sent later).
- **One notice per run:** "submitted", or "ranking updated" with your place when it beats your best.
- **Every record says which version of the game it was played in.**
- **Sanctum Helper runs with the game**, knows a Sanctum's layout from the game's log as it loads, says the chosen difficulty each time, and shows the boss room in the Sanctums that have one.
- **The About page fills a wide window**, with the patch notes in two columns.

### Fixed
- **The leader's Special Offering is read on the controller layout,** and offerings that share an icon are told apart.
- **Battle Data is read with a controller,** where the cards sit higher.
- **0 and O, 1 and l are no longer mixed up in names,** on every screen aLogs reads names from.
- **A misread boss level no longer makes the DPS far too low,** and a burst of damage across several health bars is counted in full.
- **The boss bar's true ends are kept for the whole fight,** so the damage no longer stands still or jumps ahead.
- **Breaks count only when the boss is really broken:** not on a skill flash, a misread gauge or the lock icon.
- **Every player on the Party screen goes with the run,** even with an unread or one- or two-character name, and a run never goes with the previous run's players or team.
- **A record isn't lost** when you quit aLogs right after a run, when it waits hours to be sent, or when you skip the result screen quickly.
- **Bots are told apart from real players** by the Party screen's card (a real player has CP).
- **A team-mate's new best is no longer taken for yours.**
- **Holo-Battle Sim:** every gizmo and count is read, quickly, no gizmo is counted twice, and your team is known by its pictures even with nicknames.
- **Your Aniimo are known by their picture,** not the name you gave them.
- **Screens are read in your homeland,** so the Egg Heist rank after a match queued from home is sent.
- **Sanctum Helper** keeps your place on the map and the door you went in by (through a restart too), finds the layout faster, keeps it through long fights and while the game is minimized, shows the egg steadily while twined, and no longer shows a wrong map in a Sanctum it doesn't know.
- **Game data is read where the game keeps it:** an Interlink week's Special Offerings, two bosses' HP and the rarity of 11 Sim gizmos are now right.
- **Up to date with the game's 26 November update.**
- **aLogs opens again from the tray** after you've visited the Site tab.
- **The button over the game blinks less** on older installs, and 60 fight reads a second now works.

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
