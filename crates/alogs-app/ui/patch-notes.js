// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
 {
  "version": "0.1.39",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Your support skill uses are counted:** aLogs counts how often you use your three support Aniimo's Core skills and your Ultimate in an Interlink fight, and sends the counts with the run.",
     "**Open Player.log folder:** a button on the Dashboard that opens the folder of the game's own log.",
     "**Your ping, in General Settings › Network:** aLogs measures your ping to the game's server every few seconds while the tab is open, and shows how long the game took to connect to each area's own server (shared world, your own world, dungeons).",
     "**Your ping on the game (Network › Show my ping on the game, on by default):** bottom left, drawn the way the game draws your UID bottom right. The Network tab also names the server region and the servers being pinged."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Holo-Battle Sim runs say which form each Aniimo was in,** read from its card on the Victory screen.",
     "**Only runs go to the Interlink leaderboards:** your best from the game's menu stays in your own score log, and is sent only when the site counts menu scores for your account.",
     "**Lighter on your PC during an Egg Heist match:** while no screen is up, aLogs looks at the top of the game's picture, where a boss bar and the end screen's title show, and reads that title a few times a second. It used to copy the whole window on every look and read every text box each time. The end screen is still held the moment it shows, then read and sent.",
     "**Sanctum Helper is lighter on your PC in an Egg Heist run:** it looks at the minimap 30 times a second (60 before) and draws its map up to 30 times a second (60 before), and working out where you are takes a quarter to a little over half of the time it did, depending on the map (still about 15 times a second). The arrow, the view cone and the map move in steps of 1/30 s.",
     "**The Performance option \"Corner map redraws while you move\" is gone:** it changed nothing, both of its choices drew the map the same way."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**The game no longer stutters in the open world while aLogs runs:** the earlier 0.1.39 betas did work everywhere you played that belongs only in Egg Heist matches, Interlink fights and the Holo-Battle Sim.",
     "**The leader's Special Offering is read even while the characters behind the Party screen move,** and read again after the seats change.",
     "**Egg Heist loot of a million or more is read (up to 999,999,999):** a seven-digit loot was cut off at its last digit, so the match was sent without its loot and didn't show on the loot board.",
     "**Holo-Battle Sim: the MVP is never left out of the team,** even when another Aniimo looks a lot like it: the MVP card is matched against the party from the Training Details screen."
    ]
   }
  ]
 },
 {
  "version": "0.1.38",
  "intro": "",
  "sections": [
   {
    "heading": "Improved",
    "items": [
     "**aLogs rests completely while Aniimo isn't running:** no keyboard or mouse watching and nothing over your screen; the meter and Sanctum Helper start with the game and stop a minute after it closes. Anything not yet sent goes the next time you play.",
     "**Controller blocking is gone:** it couldn't stop a running game, and aLogs holds the game's controller another way. aLogs removes its old driver once, with one Windows prompt; if you say Not now, General Settings keeps a button for it."
    ]
   }
  ]
 },
 {
  "version": "0.1.37",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Breaks on your Interlink runs:** each run sends how many times the boss was broken, and the run view on the site shows it. Runs you sent before get theirs once, from your saved fight logs.",
     "**Cyrillic names** show as they are on the result, Battle Data, Party, menu and Profile screens, not as Latin look-alike letters.",
     "**Your seat is linked even when the result screen went by too fast:** aLogs tells the site you were in the run (seat and name only), so a team-mate's copy links you.",
     "**A Performance tab in General Settings:** the options that make aLogs lighter or finer sit together under one main switch, off by default. Priority and the meter's fight read rate moved here.",
     "**Diagnostics (Performance › Diagnostics, off by default):** if aLogs seems to slow your PC, turn it on and send a report; the log then says how much each part of aLogs uses.",
     "**A size limit for the meter's pictures** (Captures & logs › Size limit, 1 GB): the oldest go first, never a record waiting to be sent, your proofs or fight logs."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**The DPS meter reads the boss bar sooner and more truly:** a fight counts from the bar's first sight, the HP % shows at once, under the bar, and a mark on the bar is no longer taken for its end.",
     "**No yellow border in menus on Windows 10:** it only shows for the few seconds aLogs records a run, or while a window covers the game.",
     "**No stutter while another window is focused (Windows 10).**",
     "**A smaller download, no .NET:** the meter and Sanctum Helper are rebuilt; the download is about 46 MB instead of 80, and Sanctum Helper no longer needs Microsoft's .NET runtime.",
     "**A new first install:** a small aLogs window with a desktop-shortcut and start-with-Windows choice, instead of Windows' installer pages.",
     "**Lighter on your PC, with the same readings:** faster boss HP and counter reads, a cheaper screen-change check, work that had nothing to do now rests, and fewer pictures are kept unless Save test pictures is on.",
     "**Runs are sent sooner:** an Interlink run goes as soon as its result screen is read (it used to wait up to 45 s for Battle Data), and Battle Data or a corrected read is added to it afterwards.",
     "**Names are read side by side** in Latin, Korean and Cyrillic, about half a second a screen.",
     "**Egg Heist is sent like Interlink and Holo-Battle Sim:** your controls are held from the end screen until the match and your rank are sent, then given back at once. Ctrl+F12 always takes control back.",
     "**A notice stays up while aLogs has your controls**, and you get them back at once when the leaderboards can't be reached (everything saved is sent later).",
     "**One notice per run:** \"submitted\", or \"ranking updated\" with your place when it beats your best.",
     "**Every record says which version of the game it was played in.**",
     "**Sanctum Helper runs with the game**, knows a Sanctum's layout from the game's log as it loads, says the chosen difficulty each time, and shows the boss room in the Sanctums that have one.",
     "**The About page fills a wide window**, with the patch notes in two columns."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**The leader's Special Offering is read on the controller layout,** and offerings that share an icon are told apart.",
     "**Battle Data is read with a controller,** where the cards sit higher.",
     "**0 and O, 1 and l are no longer mixed up in names,** on every screen aLogs reads names from.",
     "**A misread boss level no longer makes the DPS far too low,** and a burst of damage across several health bars is counted in full.",
     "**The boss bar's true ends are kept for the whole fight,** so the damage no longer stands still or jumps ahead.",
     "**Breaks count only when the boss is really broken:** not on a skill flash, a misread gauge or the lock icon.",
     "**Every player on the Party screen goes with the run,** even with an unread or one- or two-character name, and a run never goes with the previous run's players or team.",
     "**A record isn't lost** when you quit aLogs right after a run, when it waits hours to be sent, or when you skip the result screen quickly.",
     "**Bots are told apart from real players** by the Party screen's card (a real player has CP).",
     "**A team-mate's new best is no longer taken for yours.**",
     "**Holo-Battle Sim:** every gizmo and count is read, quickly, no gizmo is counted twice, and your team is known by its pictures even with nicknames.",
     "**Your Aniimo are known by their picture,** not the name you gave them.",
     "**Screens are read in your homeland,** so the Egg Heist rank after a match queued from home is sent.",
     "**Sanctum Helper** keeps your place on the map and the door you went in by (through a restart too), finds the layout faster, keeps it through long fights and while the game is minimized, shows the egg steadily while twined, and no longer shows a wrong map in a Sanctum it doesn't know.",
     "**Game data is read where the game keeps it:** an Interlink week's Special Offerings, two bosses' HP and the rarity of 11 Sim gizmos are now right.",
     "**Up to date with the game's 26 November update.**",
     "**aLogs opens again from the tray** after you've visited the Site tab.",
     "**The button over the game blinks less** on older installs, and 60 fight reads a second now works."
    ]
   }
  ]
 },
 {
  "version": "0.1.36",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Each part of aLogs runs on its own switch:** the DPS meter, Sanctum Helper and sending to the leaderboards turn on and off separately, and none needs another. With the DPS meter off, your records are still sent and Sanctum Helper keeps running.",
     "**The button over the game turns everything off, and back on:** one press turns off the parts it controls, the next brings back the ones that were on. Pick those parts in General Settings › The button over the game.",
     "**A status line in the sidebar** under a part that needs a look: not signed in to the leaderboards, Sanctum Helper needing .NET 9, or a part stopped after errors.",
     "**Egg Heist runs have their party:** who played, their lead Aniimo and their team are read from the Party screen and sent with each match.",
     "**Egg Heist's rank screen is read and sent after a match,** on keyboard or controller, with the points that match gained or lost.",
     "**aLogs can press Next on Egg Heist's end screen:** with Leaderboards › Automation on, it moves on to the rank screen once the end screen is read. Turn just this off under Sanctum Helper › Egg Heist on the leaderboards.",
     "**Inputs are held until a run is sent:** with Leaderboards › Automation on, your presses are ignored while a result is read and sent, so nothing gets skipped. The notice shows, then they come back, after 10 seconds at most.",
     "**Show an example of the DPS window:** DPS Meter › Overlay can show it with made-up numbers, so you can place it without a fight.",
     "**Windows 10: capture only the game window:** a new switch in General Settings keeps other programs' overlays out of what aLogs reads and out of your proof pictures. Windows then draws a yellow border round the game while aLogs is capturing. About explains both ways.",
     "**A heads-up about Discord's overlay:** Discord draws it inside the game's own picture, so it ends up in proof pictures. aLogs says so once, with where to turn it off."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Result, Party, menu and Battle Data screens are read from the game window itself on Windows 10,** so nothing on top of the game gets into what's read or sent. Windows shows its yellow border for a moment while one of these screens is up, even with the switch above off.",
     "**Runs are sent sooner:** a run goes as soon as its pictures are taken and its numbers are read, and your inputs come back right after.",
     "**Battle Data opens sooner:** View Battle Data is clicked as soon as the result screen is read, and moving your mouse no longer pulls the click off the button.",
     "**Party screen reads take under half the time,** with the same answers.",
     "**Scores the site already has aren't sent again:** this covers a menu best on your board row and an unchanged Egg Heist rank.",
     "**Checking for updates copes with GitHub hiccups:** it tries again when a download server has trouble, and an update it found still shows if its download fails.",
     "**The updating window** shows the animated aLogs icon and says which beta it's installing.",
     "**Notices belong to their part:** each shows only while its part is on. \"Tell me when a record is sent\" moved to Leaderboards › Sending.",
     "**A problem in one part no longer stops the others:** only that part stops and the sidebar says so. Turn it off and on to try again.",
     "**Lighter with only sending on:** with the DPS meter off, bosses out in the world aren't followed."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Teams on the Party screen** are read far more often, look-alike Aniimo aren't mixed up, and each run sends its own teams instead of the previous run's.",
     "**Special Offerings and Season Buffs** are read wherever the game draws the panel, including offerings like Resurgence, a change made late, and someone else's party. Your own lobby's Season Buffs no longer go with their run.",
     "**Party screens aren't missed or cut short:** one is read right up to the fight, even when its title reads oddly. A name missed on one read no longer drops that player, and lead Aniimo and your own name stay on their cards.",
     "**Battle Data numbers are read far more strictly:** each comes from its own spot on its own card once the cards stop moving, and only goes out after two reads agree. One player's numbers can no longer land on another's card.",
     "**Result pictures are the screen that was read,** never a loading screen the game had moved on to.",
     "**Names go to the leaderboards correctly:** a misread on the Party screen can't replace a clearer read from the result screen, a Korean name read from your menu or Profile stays Korean, and AI teammates the game renames stay marked as AI.",
     "**Egg Heist results are read properly:** Loot This Match and Total Defeats are sent once two reads agree, a match can't be sent twice, and leaving the rank screen quickly doesn't lose your rank.",
     "**Sanctum Helper's maps in Egg Heist:** they stay up after Interlink or Holo-Battle Sim and with the \"Escape Condition\" panel showing, and they go away after you leave. They no longer show in a Pathfinder challenge.",
     "**Sanctum Helper keeps your spot on the map screen:** backing out of the map (M, or Select on a controller) carries on from where you were.",
     "**The DPS meter no longer starts on the Party screen:** a player's title banner there could pass for a boss bar.",
     "**HP labels stay put:** a boss bar read short could put a label over its right end, and then labels disappeared or the HP % froze.",
     "**Dragging the DPS window or an HP label no longer loses it off screen,** and a spot saved off screen is forgotten so the window comes back.",
     "**General Settings no longer has a second scrollbar.**"
    ]
   }
  ]
 },
 {
  "version": "0.1.35",
  "intro": "",
  "sections": [
   {
    "heading": "Fixed",
    "items": [
     "**Holo-Battle Sim's Gizmo screen** is read again after a win without a first clear: that Victory screen has no Rewards Earned row, so its coins, gizmo counts and gizmo row sit lower, and aLogs read none of them and gave control back at once. It reads both layouts now, and opens the Gizmo screen at the right spot.",
     "**Holo-Battle Sim's gizmos** are recognised when aLogs starts while you're already in a Sim run."
    ]
   }
  ]
 }
];
