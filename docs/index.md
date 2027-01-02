# Evil Islands eXtender

Engine fixes and tweaks for Evil Islands: Curse of the Lost Soul.

eix implements most of the features of EI [addon.dll](addon.md) and includes built-in versions of
[SpellAddon](spelladdon.md) and [EI_Plugin](ei-plugin.md). It adds [fixes](engine.md#fixes) and
[features](engine.md#features). Scripts can be written in the game's own language ([script reference](scripting.md))
or in [Lua](lua.md) ([Lua reference](lua-reference.md)).

{{#include ../README.md:compat}}

{{#include ../README.md:install}}

## Reference

| Page | Content |
|---|---|
| [Recipes](recipes.md) | Common changes: which file, which keys, which values |
| [Script reference](scripting.md) | Every function and command of the game's script language, the original's and eix's |
| [Lua](lua.md), [Lua reference](lua-reference.md) | The Lua host, and the functions and callbacks of a mod's script |
| [Addon and loader](addon.md) | Settings of `config.reg` and `ai.reg`, console commands, start-up behavior |
| [SpellAddon options](spelladdon.md) | Every `spelladdon.ini` option |
| [EI_Plugin](ei-plugin.md) | Multiplayer and gameplay settings, legacy INI import and script commands |
| [Fixes and features](engine.md) | Fixes of game.exe defects that eix adds; its own features: game options, AutoPause, encumbrance, FLAC music, INI variables |
| [eix.ini](eix-ini.md) | eix's own settings: engine fixes, EI_Plugin, AutoPause, encumbrance, FLAC music, debug checks |
| [Development](development.md) | Building, testing, releasing and publishing this site |

{{#include ../README.md:report}}

Source and releases: [github.com/BGforgeNet/eix](https://github.com/BGforgeNet/eix).
