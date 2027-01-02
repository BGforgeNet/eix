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
| `NPlayers` | 1 to 12, default 6. Values outside this range use 6. A value other than 6 preselects that many for Max Players when you create a game, lets that slider go up to that number (at least 7), makes room across the top of the base screen for more players' faces, and fits at least 7 portraits in a row at the bottom of the screen. Above 7, players with this setting use compact portraits. |
| `PK` | 0 (default) keeps the game's cooperative rules: players cannot damage or loot each other's characters, and everyone sees all players' characters. At 1, set by the host, players can damage and loot each other's characters, and you see another player's characters only while your own have spotted them. God mode still protects a character. |
| `Pause` | 0 (default) keeps the game's rules: only the host can pause, and any player can resume. At 1, only the host can pause and resume. At 2, all players can pause and resume. At 3, a hosted game cannot be paused, by a player or by the game itself, and a paused game can still be resumed. |
| `Briefings` | At 1 (default), finishing a conversation in multiplayer, as host or guest, marks its topic done and runs the topic's completion script on that player's computer. At 0, a multiplayer game does neither, as the game does. |
| `MasterServer` | Leave empty (default) to use the game's multiplayer master server setting. A DNS name or IPv4 address selects the server for listing and registering public games. |
| `SecondMaster` | Leave empty for no second master. A DNS name or IPv4 address receives public game announcements with the players' in-game names and supplies the game list if the primary master cannot be reached. Both masters use port 28004. |
| `NewMaster` | 1 sets the second master to `hat.gipat.ru` if `SecondMaster` is absent. Defaults to 1 with an imported INI and 0 otherwise. Set `SecondMaster=` to disable the second master explicitly. |

Pause modes 1 and 2 announce both pause and resume. The host uses a custom `reserved_03` resume text if supplied
and provides fallbacks for stock English, German and Russian texts. Mode 3 leaves resume and single-player
pausing available.

## Gameplay

| Key | Value |
|---|---|
| `AutoAim` | 0 (default) leaves the body part random. A nonzero value aims at the head, as "Aim at head" does, when you order an attack without choosing a body part and when a unit that follows the party AI attacks an enemy of its own choosing: your characters; units that scripts add with `AddUnitToServer` or give `UMPlayer`, until a script gives them another behaviour such as `UMAggression`; and creatures charmed with an unlocked Charm spell. An ordered attack that a character takes up again after an interruption stays random. The numpad can still select a body part for a manual attack. In multiplayer, the host's value covers the attacks that units start on their own. |
| `Fixes` | 1 (default) shows a unit's Armor in its info panel with one decimal, as item descriptions do, where the game cut it to a whole number; refreshes the skins of monsters and animals as the game does for humans and orcs; gives heroes and party members of other figures than human men and women, such as orcs, a male or female face; lists heroes of every figure on the multiplayer new-hero screen, where the game lists only human men and women; and shows a stand-in face, or none, for another player's hero that your game's database lacks, where the game crashes. At 0, the game handles these as usual. |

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

- [SaveVars](scripting.md#savevars), in a multiplayer game, remembers session variables `var_0` through `var_9` (a
  guest remembers zeros) and saves your hero and party to their hero file. [LoadVars](scripting.md#loadvars)
  restores those values in a hosted game.
- [SetCallback](scripting.md#setcallback) registers commands to run after every attack on or damage to a living
  unit, whether it lands or not. They can read the attacker and the unit with
  [CBGetObjectArg](scripting.md#cbgetobjectarg).
- [GSGetSyncVar](scripting.md#gsgetsyncvar) and [GSSetSyncVar](scripting.md#gssetsyncvar) read and write synchronized
  player variables in a network game.
- [AddMercenary](scripting.md#addmercenary) and [RemoveMercenary](scripting.md#removemercenary) are accepted so that
  legacy scripts load; they do nothing.

With `Scripts=1` and `LegacyScripts=1`, `FloatToStr(value)` uses six significant digits. `StrToFloat` reads a decimal
with an optional leading minus sign and returns zero for invalid text, with the sign preserved. `GetPlayerOfUnit`
returns 0 for an unowned unit. `NearestUnit` and `UnitsNearPoint` search every object on the map in EI_Plugin's
order, and only filter bits 1 (units) and 2 (other objects) count. For a unit whose ID is not between 1000000000 and
1999999999, such as one the map places, `GetArmor` returns its total computed protection for any body slot.
`GetUnitExp(unit)` returns 0 if the unit is missing. Explicit float precision and named experience fields remain
available.

### Synchronized player variables

An eix host sends variable updates to eix guests through the game's ordinary variable message. An eix guest can
write a name for their own player after the host lists it in `GuestSyncVars` and sets it for that player with
`GSSetSyncVar` since they joined. With EI_Plugin's own commands on the other side, an EI_Plugin host's values reach
an eix guest that sets `LegacyScripts=1` and `Test=1`, and an EI_Plugin guest can write a listed name on an eix host,
but an eix guest cannot write on an EI_Plugin host.

## External EI_Plugin

An external ASI controls its own game patches through `EI_Plugin.ini`, and eix's multiplayer, gameplay and graph
settings have no effect. With a supported ASI, eix supplies the script commands and the synchronized variables, set
by `Scripts`, `Test`, `LegacyScripts` and `GuestSyncVars` in `eix.ini`. An incompatible
ASI can disable addon groups or stop startup, depending on the mod's `AddonVersion`. See
[Automatic groups](addon.md#automatic-groups).
