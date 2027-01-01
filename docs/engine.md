# Fixes and features

eix's own changes to game.exe, beside the originals' features: [fixes](#fixes) of defects that the original
addon.dll and SpellAddon leave, [debug checks](#debug-checks) and [features](#features). The engine fixes, game
options and debug checks use [eix.ini](eix-ini.md); the `ShowTutorialDefault` option is read from the mod's
`config.reg`.

## Fixes

Code: `crates/addon/src/fixes/`, one module per fix, applied in table order after the patch groups.

- A fix changes nothing a player sees, except the mod setting below. The changes a player sees are
  [game options](#game-options), switched in the same section.
- No fix writes a place a SpellAddon feature patches, or changes what a multiplayer peer computes.
- addon.log lists each fix under `fixes`: applied, failed with the reason, or off. With `Enabled` 0 one line says no
  fix applied, and only the mod setting is listed.

The switches are in [eix.ini](eix-ini.md#enginefixes)'s `[EngineFixes]` section.

A mod's `config.reg` can set `[MOD] ShowTutorialDefault`: the "Show tutorial" option's value while the game has
none stored, as on a first start. The game stores the option at exit, so the player's later choice wins. Without the
key the game's default (on) stands. `Enabled` 0 does not turn it off.

| Fix | Before | After |
|---|---|---|
| HeapPadding | heap overruns crash under Wine (lobby, shops, looting) | blocks padded (about 14 % more heap) |
| TimerResolution | frame times snap to 15.6 ms on Windows 10 2004+ | 1 ms timer |
| CastTargetGone | a cast whose target leaves the world crashes the server | the order ends |
| SectorMapDuplicate | a unit enters the sector map twice when its order targets itself (a walking unit casting a spell on itself), a lever, door or gate changes state over it while it stands idle, a script's `SetCP` moves an object onto it while it stands idle, or a scale change finds it no free cell and kills it; once it is deleted, the AI can crash on the entry left behind | one entry, warning |
| SectorMapReusedId | an object created under the id of one already in the world, as when a .mob file is loaded again or two share ids, leaves the old one in the sector map; once it is deleted, the AI can crash on its entry | the old object leaves the sector map and stops being updated, warning |
| SectorMapZoneReset | a zone loaded on the map the previous zone used frees the old objects but leaves them in the sector map; the AI can crash on them | each object leaves the sector map before it is freed, as a removed object does |
| KillScriptOutside | `KillScript` outside a script writes through null (AntiCrash on) | reported, game goes on |
| LowercaseTable | slow per-character lower-case conversion in parsing and lookups | cached; zone loads about 30 % faster |
| ViewDepthInit | uninitialised depth can crash the draw sort on a first zone load | depth starts at 0 |
| MorphOffsets | drawing a unit's shadow before its first animation update can crash the game | new vertex offsets start at zero, leaving the model in its base shape until the animation supplies them |
| MappedFileMessage | a failed-open message over 210 bytes overflows its buffer | path cut at 210 |
| PresentFailure | a screen lock or UAC prompt in full screen ends the game | flip waits, frame skipped |
| FullScreenFallback | a refused full-screen mode crashes | next larger mode, game in its top left corner |
| ScreenshotRowPadding | screenshots at some widths read past their buffer | buffer sized right |
| BriefingText | a guest joining during a briefing crashes the host | dialogue goes on |
| UnitPanelText | the unit panel stalls the frame for its text | drawn in memory, copied on change |
| StreamWait | a music change spins the main thread | the wait sleeps |
| QuestSort | quests without a `#quest` entry crash or hang the journal | sorted first |
| ExitIndex | a zone with unloaded exits crashes the briefing screen | empty exit, warning |
| FatalErrorExit | a fatal error with AntiCrash off crashes on shutdown | clean exit, same code |
| UnknownScreen | an unknown game state from the host crashes the client | logged, ignored |
| DiplomacySides | a side outside 0..31 reads and writes past the tables | hostile, unchanged, warning |
| MissingPlayerMode | a party member with cleared modes crashes the party check | skipped |
| NoAudioDevice | no audio device: movies crash | runs silent, warning |
| EmptyMusicTheme | an empty theme track list divides by zero | plays nothing, warning |
| ZoneModeText | `%` in a theme name read as a format | printed as text |
| StreamFadeLock | a fade races the stream thread | takes its lock |
| PointLightOverflow | the 257th script light overruns the table | refused, warning |
| EmptyItemStrip | a missing constructor record crashes a camp or shop strip | empty list, warning |
| UnregisteredLight | a light removed twice or moved before added corrupts memory | ignored, warning |
| FindHandleLeak | each music track leaks a file search handle | closed |
| LoadFailureLeaks | a failed read and two failed texture loads leak | freed |
| TruncatedScript | a script ending mid-statement crashes or hangs the game | "Unexpected end of file" |
| VertexLighting | 3DfpFPU.dll lights vertices in slow x87 code | SSE, four at a time, same colours bit for bit, also with Universal Mod's um-engine.dll |

### Debug checks

Checks that look for engine defects while the game runs. Each is off by default and has its own key in
[eix.ini](eix-ini.md#debug)'s `[Debug]` section; `[EngineFixes] Enabled` 0 does not turn them off. addon.log lists
each under `fixes` and logs its first 16 findings as warnings.

| Check | Finds | Does |
|---|---|---|
| SectorMapCheck | a unit's entries left in the sector map after the unit is removed, and any unit entry left after a zone is reset (a zone reset removes every object) | unlinks each entry, warning |

## Features

AutoPause and encumbrance are off by default, FLAC music and INI variables on; the game options each have their own
default.

### Game options

Window, display and start-up changes. Each has its own key in [eix.ini](eix-ini.md#enginefixes)'s `[EngineFixes]`;
`UnitShadowResolution`, `KeepRunningOnFocusLoss` and `ClipCursorToWindow` are off by default, the others on. The
focus options change the window only, never full screen. `Enabled` 0 there turns all of them off. addon.log lists each
under `fixes`.

| Option | Before | After |
|---|---|---|
| KeepWindowOnFocusLoss | in a window, the game minimises on focus loss | stays on screen, paused |
| KeepRunningOnFocusLoss | in a window, the game pauses (tick, sound, input) and minimises on focus loss; a multiplayer client falls out of step | keeps running and playing, not minimised |
| ClipCursorToWindow | in a window, the cursor leaves it | confined to the client area while the window has the focus; let go on focus loss, minimising and closing |
| UnitShadowResolution | unit shadows are 64 by 64 pixels | 128 or 256: a sharper edge, more video memory and work per shadowed unit; rendering only |
| SmoothCamera | panning stutters: a tick's camera step lands in one frame | spread over frames, same speed |
| PlayerListOnJoin | a client may see an empty player list until players change | refreshed when its player arrives |
| SkipDiscCheck | the starter's game.exe asks for the game disc | starts without it, as GOG's exe |
| UnitPanelSpells | the unit panel's values page shows no spells of a unit outside the party | each spell below the values: its icon and "Effect:" with its value, as the spell windows show it; a page taller than the panel gets the game's scroll bar (arrows, thumb, and the mouse wheel over the page instead of the camera's zoom); single player and the host only |
| SpellsNeedAcceptedSkills | the camp's spell constructor counts skills bought on the skills page before the purchase is accepted, so undoing the purchase keeps the spells made with them | counts each hero's skills as last accepted |
| MapMarkerHighlight | on Gipat's map, pointing at the marker of a brief zone (the village, the witch's home) also lights the zone it sits on, even where that zone has a marker of its own | lights the marker alone, as on the other allods; the two still light together where they share one marker |

`KeepRunningOnFocusLoss` covers `KeepWindowOnFocusLoss` in a window: with both on, the game never sees the focus loss,
so nothing pauses and nothing minimises. With `KeepRunningOnFocusLoss` 0 the second still keeps the window on the
screen, paused. Minimising the window yourself stays the game's: it pauses, and resumes when the window is restored.

### AutoPause

AutoPause can pause the game when a party member's health drops low, an enemy comes into view, an enemy turns on
the party, or an enemy in view dies. Each event has its own [setting](eix-ini.md#autopause). addon.log names the
event that triggered the pause request.

By default these settings apply only in single player. With `Multiplayer=1`, the host checks all players' parties
and requests a pause for everyone through the game's normal pause command. Guests' settings have no effect.
Enemy sightings and attacks still wait for the enemy to appear on the host's screen or for the timeout below.

- Health: a party member's health drops below a limit of `Health` or `HealthPercent`. Each key takes a list; per
  member, every limit becomes hit points from that member's maximum, the two keys form one set, and limits equal in
  hit points count once; a percentage is at least 1 hit point. A member pauses the game when its health falls below
  a limit it was at or above at the last check; a drop past several limits at once pauses once. A limit pauses once
  per drop: the member's health must be back at or above it before the next drop below it pauses the game (45
  healed to 60 re-arms 50, not 75). A member that is already low when it comes into view (a zone loads, a new
  member joins) only sets its state and does not pause the game. A drop that leaves the member at 0 or below (dead)
  does not pause the game either. addon.log names the limit crossed.
- An enemy is a living unit without a player that is hostile to the party's side. The party's view is what its
  members see, as the script `PlayerSee` gives it.
- `EnemySighted` and `EnemyAggro` pause once per encounter: the next pause comes after no enemy is left in view, or
  aggressive, and one appears again. Enemies already in view, or aggressive, when a game loads pause it as soon as
  one is shown.
- `EnemySighted` waits until the game shows an enemy, and `EnemyAggro` until it shows the aggressor: the game draws a
  unit only once the party's view reaches it, and then fades it in over about a second of play, which a pause would
  stop. So the fade-in goes on while the game is paused, at the pace play would give it: the paused screen fades the
  enemies in view, or the aggressor, in, and play resumed mid-fade carries on from there. If none is shown within
  about four seconds of play, it pauses anyway; a loading zone uses none of that time.
  addon.log's pause line gives the enemy's state on screen and whether that wait ran out.
- `EnemyAggro` does not pause when the party struck first: a party member attacks the enemy, or casts an attack spell
  at it, or did so within about two seconds of play (a spell still in flight). The encounter still counts as
  started, so enemies joining that fight do not pause the game either. addon.log names the enemy, and why it did not
  pause.

### Encumbrance

The load a hero carries slows running, and makes running cost more stamina; above the hero's maximum load it slows
walking too. Load and maximum load are the encumbrance figures of the hero panel; their ratio is the encumbrance below
(1.0 at the maximum). The rates are [settings](eix-ini.md#encumbrance).

- Running speed is 100% - `RunSlope` x encumbrance: with the defaults 80% at the maximum load, 60% at twice it.
- Walking, sneaking and crawling keep the game's speed up to the maximum load, then lose `WalkSlope` per extra
  maximum load: 80% at twice the maximum.
- Turning while walking or standing slows with the running speed: the game turns a walking or standing unit at its
  running pace.
- Running drains the stamina the game's run system takes, divided by the load's running speed: at 80%, 1.25 times as
  much. Wounded legs slow the hero without raising the drain. `RunDrain` scales the extra: 0 keeps the game's drain,
  50 halves the extra.
- No load stops a hero from running; wounded legs still slow every movement and stop running, as in the game.
- The speeds follow the load when the game recomputes a hero's statistics (regeneration, damage, healing, effects),
  not at the moment an item is equipped.
- With SpellAddon's `encumbrancemovespeed` also on, both slow movement; addon.log warns. SpellAddon's
  `heroalwayscanrun` changes the same byte as this feature. Its run settings (`newrunsystem`, `runconst`) decide the
  drain that `RunDrain` scales.

### FLAC music

eix plays a music or streamed-sound track from `Stream\<name>.flac` when there is one, in place of `<name>.mp3`: the
mod's `Stream` folder first, then the game's. The order is the mod's `.flac`, the mod's `.mp3`, the game's `.flac`,
the game's `.mp3`.

- The track keeps its `.mp3` name in the game: `music.reg` names and `streamsn.reg` sections (`<name>.mp3`) stay.
- Mono or stereo, any sample rate, up to 32 bits a sample. The game plays 16 bits: a wider sample is dithered down.
  Packs can mix FLAC and MP3 tracks.
- A track's level: the standard ReplayGain Vorbis comment `REPLAYGAIN_TRACK_GAIN` sets its gain in decibels (`-10.2`
  or `-10.2 dB`, from -100 to 100). `EIX_GAIN`, in the same form, wins over it, for a pack whose tracks must play as
  loud as the game's own MP3s rather than at a reference loudness. The album gain and the peak tags are ignored. The
  gain and the dither come before the game's music volume, which is left as it is. A track with neither tag, or at
  0 dB, plays at its own level, and a 16-bit one bit for bit.
- Loops: the game cuts a looping track where its stream counter meets the `streamsn.reg` marker and plays it again
  from the start, often mid-phrase. With a FLAC, the music at the cut fades out over the first 10 ms of the restart,
  about as far as the MP3 decoder's own overlap carries it, so the cut does not click. The loop points are the
  same as the MP3's from the second loop on. The first loop differs because the MP3 decoder skips its stream's
  first 2304 samples and plays to the file's end, while a FLAC plays from its first sample to the marker.
- addon.log names each FLAC file played and the gain it takes. A file that does not decode plays silence, with a
  warning; a gain tag that is no number of decibels is a warning too, and the track plays at its own level.
- Briefing speech (`speech.res`) stays MP3.
- On by default; [eix.ini](eix-ini.md#music)'s `[Music] Flac=0` turns it off.

### INI variables

A script's `GSGetVar(0, "ini.<file>.<section>.<key>")` reads `key` in `[section]` of `<file>.ini` as a number, so a
mod's map scripts can take settings from an INI file. [Mod settings for map scripts](recipe-map-script-settings.md)
shows the use.

- The file comes from the mod's folder (`Mods\<mod>`), else the game folder. `<file>` is a plain file name: a name
  with `\`, `/` or `:` reads the game's variable.
- Each file is read once, at the first variable that names it: a change applies at the next game start.
- A missing file, section or key, or a value that is not a number, reads 0. addon.log notes a missing file once by
  its file name, without a line for each key in it; in a file that exists, it notes each missing section or key or
  nonnumeric value once by the variable's name. The decimal point is `.` or `,`; names ignore case. The key is the
  rest of the name, dots included.
- Nothing is stored: saves hold no INI values, and multiplayer clients are sent none. Each machine reads its own
  file.
- Without eix the game reads 0 for such a name, as for any variable never set.
- Always on; other variable names keep the game's own lookup.
