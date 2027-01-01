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

This setting takes effect independently of `[EngineFixes] Enabled`. If the game folder contains a detected
`EI_Plugin.asi` build, the external plugin controls the option through its own INI.

## Debug

[Debug checks](engine.md#debug-checks) for engine defects, all off by default. A check costs time where it looks,
so leave it off for play.

| Key | Value |
|---|---|
| `SectorMapCheck` | 1: after each removal of a unit and each zone reset, look for unit entries the sector map kept, log them and unlink them; 0 (default): off |
