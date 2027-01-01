# eix.ini

eix's own settings, in `eix.ini` in the mod's folder (`Mods\<mod>`, beside its `config.reg`). Without one there, or
with no mod selected, eix reads the game folder's (beside `spelladdon.ini`); it reads one of the two, without merging
them. Without either file, every key takes its default. The package's copy holds every key at its default.

addon.log names the file read, or the places looked in when there is none, and each value left out with the reason.

## EngineFixes

The switches of the [fixes](engine.md#fixes) and the [game options](engine.md#game-options):

| Key | Value |
|---|---|
| `Enabled` | 0: all fixes off; else on (default 1) |
| `KeepWindowOnFocusLoss`, `SmoothCamera`, `PlayerListOnJoin`, `SkipDiscCheck`, `UnitPanelSpells`, `SpellsNeedAcceptedSkills` | 0: the game's behaviour for that option; else on (default 1) |
| `UnitShadowResolution` | 64 (default): the game's; 128 or 256: sharper unit shadows; another value is logged and stays 64 |
| `KeepRunningOnFocusLoss`, `ClipCursorToWindow` | 0 (default): off; else on |

## AutoPause

[AutoPause](engine.md#autopause) applies to single player by default. To use it as host, set `Multiplayer=1`
and enable at least one event, for example `HealthPercent=25`. All settings default to off.

| Key | Value |
|---|---|
| `Health` | A list of limits in hit points, such as `40,20`; 0 or empty (default): off |
| `HealthPercent` | A list of limits as percentages of the member's maximum hit points, 1 to 100, such as `75,50,10`; 0 or empty (default): off |
| `EnemySighted` | 1: an enemy comes into the party's view while none was in view, once its model is drawn |
| `EnemyAggro` | 1: an enemy turns on a party member while no enemy was aggressive to the party, unless the party attacked it first |
| `EnemyDead` | 1: an enemy in the party's view dies, whoever killed it |
| `Multiplayer` | 1: when hosting, request a pause for everyone on the selected events across all parties |

`Health` and `HealthPercent` take comma-separated lists; spaces around the commas are fine, and a single value works
as a list of one. A 0 in a list adds no limit. An entry that is negative, is a percentage above 100 or is not a
number is logged as a warning and left out; the rest of the list applies. A list keeps its first 8 entries.

```ini
[AutoPause]
Health=0
HealthPercent=75,50,10
EnemySighted=1
EnemyAggro=0
EnemyDead=1
```

## Encumbrance

The rates of [encumbrance](engine.md#encumbrance), off by default. Encumbrance is load over maximum load (1.0 at
the maximum).

| Key | Value |
|---|---|
| `Enabled` | 1: on; 0 (default): the game's movement |
| `RunSlope` | Running speed lost per maximum load, in percent, 0 to 100 (default 20) |
| `WalkSlope` | Walking speed lost per maximum load above the maximum, in percent, 0 to 100 (default 20) |
| `MinSpeed` | The lowest speed either reaches, in percent, 10 to 100 (default 50) |
| `RunDrain` | How much of the extra running drain applies, in percent, 0 to 200 (default 100) |

A value out of its range is logged and takes its default.

```ini
[Encumbrance]
Enabled=1
RunSlope=20
WalkSlope=20
MinSpeed=50
RunDrain=100
```

## Music

| Key | Value |
|---|---|
| `Flac` | 1 (default): a track plays from its `.flac` when there is one ([FLAC music](engine.md#flac-music)); 0: only the game's own stream code runs |

## EIPlugin

| Key | Value |
|---|---|
| `AutoAim` | 0 (default): use the game's random target part. A nonzero value makes plain attacks and attacks issued by the player-mode AI aim at the head. The numpad can still select a body part for a manual attack. |
| `Briefings` | 1 (default): a multiplayer guest queues the local completion script when it sends a briefing completion to the server. 0: use the game's normal completion. |
| `Pause` | 0 (default): normal multiplayer pause rules. 1: the host controls pause and resume. 2: all players can pause and resume. 3: refuse new pauses in hosted games, including native server requests. Resume remains available. Modes 1 and 2 announce both actions. The host uses a custom `reserved_03` resume text if supplied and provides fallbacks for stock English, German and Russian texts. |
| `NPlayers` | 1 to 12, default 6. A value other than 6 sets the initial room size, widens chat, and sets the slider maximum and portrait columns to at least 7. Above 7, players with this setting use compact portraits. |
| `PK` | 0 (default): cooperative damage, looting and visibility rules. 1: the host allows damage and looting across parties and shares other players' units when detected by the receiving party. God mode still protects a unit. |
| `GraphGen` | 0 (default): load the zone's graph as usual. 1: a modmaker's mode that updates the AI graph embedded in each zone's `.mob` on entry, saves the first input as `.mob.bak`, then reloads the zone. |
| `MasterServer` | Empty (default): use the game's multiplayer master server setting. A DNS name or IPv4 address uses that server for listing and registering public games. |
| `SecondMaster` | Empty (default): no second master. A DNS name or IPv4 address receives a copy of public game announcements and supplies the game list if the primary master cannot be reached. Both masters use port 28004. |
| `NewMaster` | 1 uses `hat.gipat.ru` as the second master when `SecondMaster` is omitted. Defaults to 1 with an imported INI and 0 otherwise. Set `SecondMaster=` to disable the second master explicitly. |
| `Scripts` | 1 (default) enables the script commands specific to EIPlugin. Set 0 to keep only the addon commands and their ordinary behavior. |
| `Test` | 1 also enables experimental commands, including the death callback and player sync variables. Defaults to 0 with `LegacyScripts=1` and 1 otherwise. |
| `LegacyScripts` | 1 uses EIPlugin behavior for shared commands. Defaults to 1 with an imported INI and 0 otherwise. |
| `GuestSyncVars` | Empty (default): only the host can use `GSSetSyncVar`. List up to 64 comma-separated variable names, each up to 96 bytes, that the server permits guests to write for their own player. An EIx guest can issue the command after the host sets that variable with `GSSetSyncVar`. |
| `Fixes` | 1 (default): show decimal item damage, refresh skins for units other than the hero, choose faces by model sex, and use a neutral portrait prototype when the player's prototype is missing. 0: use the game's handling. |

These settings take effect independently of `[EngineFixes] Enabled`. With no detected external ASI,
EIx reads `[CONFIG]` from `EI_Plugin.ini` in the game folder as defaults. The imported profile uses
`NPlayers=7` when the key is missing. Values under `[EIPlugin]` in `eix.ini` take precedence. With an
external ASI, the plugin controls its game patches through its own INI. With a supported ASI in addon mode,
EIx supplies the script commands and their variable transport using `eix.ini`.

With `LegacyScripts=1`, `FloatToStr(value)` uses six significant digits, `StrToFloat` reads a decimal
with an optional leading minus sign and returns zero for invalid text, and `GetPlayerOfUnit` returns 0
for an unowned unit. `NearestUnit` and
`UnitsNearPoint` use the object map's bucket order and the unit and non-unit filter bits. In this mode,
`GetArmor` uses computed protection for units outside the text-key ID range. Explicit float precision
and named experience fields remain available.

Experimental variable synchronization is supported between EIx peers. An EIx host sends updates through the
game's ordinary variable message. Guest writes on an EIx host require authorization through `GuestSyncVars`.
The original ASI's experimental commands and EIx do not synchronize reliably with each other.

## Debug

[Debug checks](engine.md#debug-checks) for engine defects, all off by default. A check costs time where it looks,
so leave it off for play.

| Key | Value |
|---|---|
| `SectorMapCheck` | 1: after each removal of a unit and each zone reset, look for unit entries the sector map kept, log them and unlink them; 0 (default): off |
