# EI_Plugin

eix includes EI_Plugin's multiplayer options, gameplay patches, graph generator and script commands. The original
HTTP updater is replaced by [eix release packages](https://github.com/BGforgeNet/eix/releases).

## Configuration

Set these options under `[EIPlugin]` in [eix.ini](eix-ini.md). The active mod's `eix.ini` takes precedence over
the game folder's file as a whole. `[EngineFixes] Enabled` has no effect on these settings.

When eix detects no external EI_Plugin ASI, it reads `[CONFIG]` in the game folder's `EI_Plugin.ini` for defaults.
It imports `NPlayers`, `NewMaster`, `Scripts`, `Test`, `PK`, `Pause`, `AutoAim`, `GraphGen`, `Briefings` and
`Fixes`. If the legacy file exists, `NPlayers` defaults to 7, `NewMaster` to 1 and `LegacyScripts` to 1. Values
in the selected `eix.ini` take precedence. The packaged `eix.ini` leaves importable values commented out so the
legacy defaults apply. `MasterServer`, `SecondMaster` and `GuestSyncVars` are read from `eix.ini` only.

## Multiplayer

| Key | Value |
|---|---|
| `NPlayers` | 1 to 12, default 6. Values outside this range use 6. A value other than 6 sets the initial room size, widens chat, and sets the slider maximum and portrait columns to at least 7. Above 7, players with this setting use compact portraits. |
| `PK` | 0 (default) uses cooperative damage, looting and visibility rules. At 1, the host allows damage and looting across parties and shares other players' units when detected by the receiving party. God mode still protects a unit. |
| `Pause` | 0 (default) uses normal multiplayer pause rules. At 1, the host controls pause and resume. At 2, all players can pause and resume. At 3, hosted games refuse new pauses, including native server requests, and still allow resume. |
| `Briefings` | At 1 (default), a multiplayer guest queues the local completion script when it sends a briefing completion to the server. At 0, the game handles completion as usual. |
| `MasterServer` | Leave empty (default) to use the game's multiplayer master server setting. A DNS name or IPv4 address selects the server for listing and registering public games. |
| `SecondMaster` | Leave empty for no second master. A DNS name or IPv4 address receives public game announcements with the players' in-game names and supplies the game list if the primary master cannot be reached. Both masters use port 28004. |
| `NewMaster` | 1 sets the second master to `hat.gipat.ru` if `SecondMaster` is absent. Defaults to 1 with an imported INI and 0 otherwise. Set `SecondMaster=` to disable the second master explicitly. |

Pause modes 1 and 2 announce both pause and resume. The host uses a custom `reserved_03` resume text if supplied
and provides fallbacks for stock English, German and Russian texts. Mode 3 leaves resume and single-player
pausing available.

## Gameplay

| Key | Value |
|---|---|
| `AutoAim` | 0 (default) uses the game's random target part. A nonzero value makes plain attacks and attacks issued by the player-mode AI aim at the head. The numpad can still select a body part for a manual attack. |
| `Fixes` | 1 (default) shows a unit's Armor in its info panel with one decimal, as item descriptions do, where the game cut it to a whole number; refreshes skins for units other than the hero when their figures are loaded, chooses faces by model sex, and uses a neutral portrait prototype when the player's prototype is missing. At 0, the game handles these as usual. |

## Graph generation

`GraphGen` defaults to 0 and loads the zone's graph as usual. Set it to 1 to update the AI graph embedded in each
zone's `.mob` on entry. eix saves the first input as `.mob.bak` and reloads the zone with the regenerated graph.
It writes the complete update to a temporary file before replacing the `.mob`.

## Scripting

| Key | Value |
|---|---|
| `Scripts` | 1 (default) enables the EI_Plugin commands. Set 0 to keep only the addon commands and their ordinary behavior. |
| `Test` | 1 enables the experimental commands when `Scripts=1`. Defaults to 0 with `LegacyScripts=1` and 1 otherwise. |
| `LegacyScripts` | 1 selects EI_Plugin behavior for shared commands when `Scripts=1`. Defaults to 1 with an imported INI and 0 otherwise. |
| `GuestSyncVars` | Leave empty (default) to give write access only to the host. List up to 64 comma-separated names to let guests write those variables for their own player. Each name can use up to 96 ASCII letters, digits, underscores, dots or hyphens. The `__eix_sync.` prefix is reserved. |

`Scripts=1` enables [AddUnitToServerByIndex](scripting.md#addunittoserverbyindex) and
[InvokeScript](scripting.md#invokescript).

`Scripts=1` and `Test=1` also enable these commands.

- [SaveVars](scripting.md#savevars) takes an in-memory snapshot of session variables `var_0` through `var_9`.
  [LoadVars](scripting.md#loadvars) restores that snapshot in a hosted game.
- [SetCallback](scripting.md#setcallback) registers a script for a combat death. The callback can read the attacker
  and the unit that died with [CBGetObjectArg](scripting.md#cbgetobjectarg).
- [GSGetSyncVar](scripting.md#gsgetsyncvar) and [GSSetSyncVar](scripting.md#gssetsyncvar) read and write synchronized
  player variables.
- [AddMercenary](scripting.md#addmercenary) and [RemoveMercenary](scripting.md#removemercenary) let legacy scripts
  load and leave the party unchanged when called.

With `Scripts=1` and `LegacyScripts=1`, `FloatToStr(value)` uses six significant digits. `StrToFloat` reads a decimal
with an optional leading minus sign and returns zero for invalid text, with the sign preserved. `GetPlayerOfUnit`
returns 0 for an unowned unit. `NearestUnit` and `UnitsNearPoint` use the object map's bucket order and the unit and
non-unit filter bits. `GetArmor` uses computed protection for units outside the text-key ID range.
`GetUnitExp(unit)` returns 0 if the unit is missing. Explicit float precision and named experience fields remain
available.

### Synchronized player variables

An eix host sends variable updates to eix guests through the game's ordinary variable message. An eix guest can
write a name for their own player after the host lists it in `GuestSyncVars` and sets it with `GSSetSyncVar`.
Synchronization with the original ASI's standalone experimental commands is unreliable.

## External EI_Plugin

An external ASI controls its own game patches through `EI_Plugin.ini`. With a supported ASI, the addon selects
its addon mode and eix supplies the script commands and their variable transport using `eix.ini`. An incompatible
ASI can disable addon groups or stop startup, depending on the mod's `AddonVersion`. See
[Automatic groups](addon.md#automatic-groups).
