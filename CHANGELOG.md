# Changelog

## 0.4.0

### Added

- A built-in [EI_Plugin](docs/ei-plugin.md), set under `[EIPlugin]` in [eix.ini](docs/eix-ini.md#eiplugin).
  - [Multiplayer](docs/ei-plugin.md#multiplayer): up to 12 players (`NPlayers`), damage and looting across parties
    (`PK`), who may pause and resume (`Pause`), and the master server and a second master for public games.
  - [Gameplay](docs/ei-plugin.md#gameplay): `AutoAim`, off by default, aims attacks at the head when no body part
    is chosen. `Fixes`, on by default, shows a unit's Armor in its info panel with one decimal, as item descriptions
    do, refreshes monsters' and animals' skins as the game does humans' and orcs', gives heroes and party members
    of figures other than human men and women a male or female face, lists heroes of every figure on the multiplayer
    new-hero screen, and shows a stand-in face, or none, for another player's hero that the local database lacks,
    where the game crashes.
  - [Graph generation](docs/ei-plugin.md#graph-generation): `GraphGen`, off by default, updates the AI graph in each
    zone's `.mob` on entry and keeps the first input as `.mob.bak`.
  - [Script commands](docs/ei-plugin.md#scripting), on by default: `AddUnitToServerByIndex` and `InvokeScript`, and
    with `Test` (on unless `LegacyScripts` is) `SaveVars`, `LoadVars`, `SetCallback`, `CBGetObjectArg`,
    `GSGetSyncVar`, `GSSetSyncVar`, and `AddMercenary` and `RemoveMercenary`, accepted without effect.
    `LegacyScripts` selects EI_Plugin's behaviour for the commands both share, and `GuestSyncVars` lets guests write
    the listed variables for their own player once the host has set them for that player.
  - In multiplayer, finishing a conversation marks its topic done and runs its completion script on the computer
    of the player who talked (`Briefings`, on by default).
  - Without an external EI_Plugin ASI, an `EI_Plugin.ini` in the game folder supplies the defaults, and its presence
    changes three: `NPlayers` to 7, unless the file sets it; the second master to `hat.gipat.ru`, unless the file
    has `NewMaster=0`; and `LegacyScripts` to 1, which also turns `Test` off. eix then looks the server up at start and
    sends it the announcements of public games, with the players' names. `SecondMaster=` in eix.ini turns the second
    master off, and eix.ini overrides the other two.

### Changed

- [DistancePointPoint](docs/scripting.md#distancepointpoint) takes an optional second point; without one it still
  measures to the origin.

## 0.3.3

### Added

- [SectorMapCheck](docs/engine.md#debug-checks), a debug check in eix.ini's new [`[Debug]`](docs/eix-ini.md#debug)
  section, off by default: logs and unlinks a unit's sector-map entries left after its removal or a zone reset.

### Fixed

- Scripts that pass the arguments SpellAddon's [script interface options](docs/spelladdon.md#script-interfaces) add,
  such as `Cast(unit, x, y, spell, target)` with `castscripttrans=2`, now load instead of failing with "Too much
  parameters".
- [SectorMapDuplicate](docs/engine.md#fixes) fixes a crash after a unit that cast a spell on itself while walking is deleted,
  such as a looted corpse. The same holds for a unit that stood idle while a lever, door or gate changed state over it
  or a script moved an object onto it, and for a unit a scale change killed for lack of a free cell.
- [SectorMapReusedId](docs/engine.md#fixes) fixes a crash after an object is created under the id of one already in
  the zone, as when a .mob file is loaded again or two .mob files share ids: the old object leaves the AI's maps.
- [SectorMapZoneReset](docs/engine.md#fixes) fixes a crash after a zone is loaded on the map the previous zone used:
  the previous zone's objects leave the AI's maps before they are freed.

## 0.3.2

### Added

- Plugins can identify eix and read its version through [EixGetApi](docs/addon.md#eixgetapi).
- Hosts can set `Multiplayer=1` under [AutoPause](docs/eix-ini.md#autopause) to request a pause for everyone
  when any player's party triggers one of the host's rules. Multiplayer AutoPause is off by default.

### Fixed

- [MorphOffsets](docs/engine.md#fixes) fixes a rare crash when drawing a unit's shadow before its first animation update.

## 0.3.1

### Added

- [eix.ini](docs/eix-ini.md) is read from the game folder when the mod's folder has none or no mod is selected, as
  `spelladdon.ini` is. addon.log names the file read, or the places looked in.

## 0.3.0

### Added

- [AutoPause](docs/eix-ini.md#autopause): `Health` and `HealthPercent` take a comma-separated list, such as
  `HealthPercent=75,50,10`; the game pauses at each limit a member's health drops below. A single value works as
  before. A hit that kills the member no longer pauses the game, and a percentage limit is at least 1 hit point.

### Fixed

- [AutoPause](docs/engine.md#autopause): `EnemySighted` pauses as soon as the game shows the enemy, and the paused
  screen fades it in at the game's pace; it paused before the game had shown and faded the enemy in, so the paused
  screen showed it only on the map, also when the party walked up to an enemy after a game was loaded. `EnemyAggro`
  likewise waits for the aggressor to be shown.
- [AutoPause](docs/engine.md#autopause): `EnemyAggro` no longer pauses when the party attacked the enemy first, as
  in a backstab; it paused as the struck enemy turned on the party.

## 0.2.1

### Fixed

- [FLAC music](docs/engine.md#flac-music): a looping FLAC track no longer clicks where the game cuts it to play
  again; the music at the cut fades out over 10 ms, as the game's MP3 decoder carries it.
- [WideScreen](docs/addon.md#launcher-settings): on the English and German game, moving the mouse on an allod's map no
  longer closes the game without a message.

## 0.2.0

### Added

- [FLAC music](docs/engine.md#flac-music): a track's `REPLAYGAIN_TRACK_GAIN` tag, or an `EIX_GAIN` tag that wins over
  it, sets its gain in decibels, so a lossless pack can match the level of the game's own MP3s. The gain is applied
  with dither; a FLAC wider than 16 bits is dithered down too, where it was cut before.

## 0.1.0

First release.

### Added

- Game builds: game.exe 1.06, Russian (EI starter's and GOG's) or English and German (GOG's, one file). eix finds the
  build at start and puts each patch at its place in that build; every patch group, fix and SpellAddon feature
  applies on both. A Lua script that reads game.exe at fixed addresses works on the build it was written for
  ([Lua](docs/lua.md#host)).
- `dinput.dll`: the addon loader, a drop-in for EI starter's Addon Loader 1.1.0.0.
- `addon.dll`: all 87 patch groups of addon.dll 0.12.4.2, the Lua host (LuaJIT 2.1) with its script functions and
  callbacks, the command line (`game.exe addon <command>`), plugins, addon.log and AutoRecover. A mod's Lua script
  defines only the callbacks it changes; the game's own code runs for the rest.
- Built-in SpellAddon: every feature key of SpellAddon 20.6's spelladdon.ini, read from the mod folder or the game
  folder. A separate `SpellAddon*.asi` is not loaded. The package's `spelladdon.ini` has every feature off apart from
  bug fixes.
- Mods read values from INI files in the mod folder: `GetIniValue` in Lua, `GSGetIniNumber` and `GSGetIniString` in
  map scripts.
- [Fixes](docs/engine.md#fixes): 30 fixes of game.exe crashes, hangs, leaks and slow paths, behind eix.ini's
  `[EngineFixes] Enabled`.
- [Game options](docs/engine.md#game-options), each with its own setting in `[EngineFixes]`:
  - On by default: `KeepWindowOnFocusLoss`, `SmoothCamera`, `PlayerListOnJoin`, `SkipDiscCheck` (the starter's
    game.exe starts without the game disc), `UnitPanelSpells` (the unit panel's values page lists the spells of a
    unit outside the party, each with its icon and effect, and gets a scroll bar, the mouse wheel over the page
    scrolling it, when it outgrows the panel) and `SpellsNeedAcceptedSkills` (the camp's spell constructor counts
    only accepted skill purchases).
  - Off by default: `KeepRunningOnFocusLoss` (a windowed game keeps running when it loses the focus),
    `ClipCursorToWindow` (the cursor stays in the window) and `UnitShadowResolution` (128 or 256 for sharper unit
    shadows).
- [eix.ini](docs/eix-ini.md), eix's own settings in the mod's folder: `[EngineFixes]`, the switches above, and
  [`[AutoPause]`](docs/engine.md#autopause), off by default: in single player the game pauses when a party member's
  health drops below `Health` hit points or `HealthPercent` of its maximum, when an enemy comes into view
  (`EnemySighted`), turns on the party (`EnemyAggro`) or dies in view (`EnemyDead`).
- [Encumbrance](docs/engine.md#encumbrance), eix.ini's `[Encumbrance]`, off by default: the load a hero carries
  slows running (20% per maximum load), and above the maximum load walking too, and running costs as much more
  stamina as it is slower; no load stops a hero from running, and wounded legs still slow every movement.
- [FLAC music](docs/engine.md#flac-music): a track plays from `Stream\<name>.flac`, the mod's or the game's, when
  there is one; eix.ini's `[Music] Flac=0` turns it off.
- [INI variables](docs/engine.md#ini-variables): a map script's `GSGetVar(0, "ini.<file>.<section>.<key>")` reads
  that value of `<file>.ini` in the mod or game folder, 0 when missing; without eix it reads 0 too.
- `[MOD] ShowTutorialDefault` in config.reg: a mod sets whether tutorials show until the player chooses.
- Bug reports: addon.log records the eix build and commit, the system, the game.exe build and the loaded modules; a
  crash adds a record naming the patch group, fix or feature behind each address, and its box points to the issue
  tracker with the files to attach. Fatal Lua errors go to addon.log too.
- Differences from the originals: [addon and loader](docs/addon.md), [SpellAddon options](docs/spelladdon.md).
- References: every game script function with its signature, eix's marked ([scripting](docs/scripting.md)), and the
  Lua API ([Lua reference](docs/lua-reference.md)); `docs/eix.lua` and a ready `docs/.luarc.json` give Lua editors
  completion and hover through the Lua language server ([editor setup](docs/lua.md#editor-setup)).
- Quirk fixes: fractional and whole-number INI values, common key aliases, skill and stealing caps, Lua alive flags
  and intelligence change marks; warnings for duplicate keys, ignored aliases and truncated switches.
- More fixes of the originals: SpellAddon features that change the same code both apply, or the one with no effect
  left is skipped with a warning; `FloatToStr` keeps a whole number's zeros and `Round` is exact; negative integers
  and signs in ai.reg and spelladdon.ini values keep their sign; the console pastes and repeats lines without a
  stray selection; the chat log escapes messages and shows colours; equal music pause limits no longer crash; every
  renewed spell effect goes; an item with no maximum condition has a repair price; Ghostliness lowers loudness too
  and visibility stops at 0; SpellAddon's hero tests all take IDs from one billion up; byte parameters outside
  0..255 warn; anonymous objects of one mob file each get their own ID; `ChargeMethod=2` gives every hero the whole
  experience; with Lua attack scripts players hurt each other only with `enablekillsinmulti`, which keeps god mode;
  `normalkey` defaults to the game's 55; a cast of no time plays at normal speed; with `disableexppenalty` a
  multiplayer game goes on when a leader dies; `gameover` script events work with `camp` on; each save load gets
  its own `expirementalfxes` iteration budget; script field indices past the unit, damage types outside the damage
  record and `Exits` counts above a zone's own are refused or capped with a warning; `IsFileExists` refuses Windows'
  other spellings of the parent folder; `aigraph` reports a graph it could not save and exits non-zero, and the crash
  box names no backup or dump that failed.
