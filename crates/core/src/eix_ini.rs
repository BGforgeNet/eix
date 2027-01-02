//! eix.ini, eix's own settings in the mod folder (`docs/eix-ini.md`): `[EngineFixes]`, `[AutoPause]`, `[Music]`,
//! `[Encumbrance]`, `[EIPlugin]` and `[Debug]`.

use crate::auto_pause::{self, Limits, Triggers};
use crate::encumbrance;

/// The section of [`FixSettings`].
pub const FIXES_SECTION: &str = "EngineFixes";

/// The `[EngineFixes]` switches with their defaults; 0 is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixSettings {
    /// `Enabled`: 0 leaves out every fix beyond the originals. Default 1.
    pub engine_fixes: u32,
    /// `KeepWindowOnFocusLoss`: 0 lets a windowed game minimise when it loses the focus, as the game does. Default 1.
    pub keep_window_on_focus_loss: u32,
    /// `SmoothCamera`: 0 moves the camera in whole game ticks, as the game does. Default 1.
    pub smooth_camera: u32,
    /// `PlayerListOnJoin`: 0 leaves a joining client's player list empty until the next change of players, as the
    /// game does. Default 1.
    pub player_list_on_join: u32,
    /// `SkipDiscCheck`: 0 lets the starter's game.exe ask for the game disc, as it does. Default 1.
    pub skip_disc_check: u32,
    /// `UnitShadowResolution`: the side in pixels of a unit's shadow texture; 64 is the game's, 128 and 256 are
    /// sharper ([`crate::engine_fixes::unit_shadow_size`]). Default 64.
    pub unit_shadow_resolution: u32,
    /// `KeepRunningOnFocusLoss`: nonzero keeps a windowed game running when it loses the focus. Default 0: the game
    /// pauses, as it does without eix (a single-player game would otherwise go on while the player is away).
    pub keep_running_on_focus_loss: u32,
    /// `ClipCursorToWindow`: nonzero keeps the cursor inside a focused windowed game. Default 0.
    pub clip_cursor_to_window: u32,
    /// `UnitPanelSpells`: 0 leaves a unit outside the player's party without its spells on the unit panel's values
    /// page, as the game shows it. Default 1.
    pub unit_panel_spells: u32,
    /// `SpellsNeedAcceptedSkills`: 0 lets the camp's spell constructor count skills bought on the skills page before
    /// the purchase is accepted, as the game does. Default 1.
    pub spells_need_accepted_skills: u32,
}

impl Default for FixSettings {
    fn default() -> Self {
        Self::read(|_, default| default)
    }
}

impl FixSettings {
    /// The switches from `int(key, default)`, a reader of `[EngineFixes]`.
    fn read(int: impl Fn(&str, i32) -> i32) -> Self {
        // A switch keeps the reader's bits, as the registry DWORDs did: any nonzero value is on.
        let value = |key: &str, default: u32| int(key, default.cast_signed()).cast_unsigned();
        Self {
            engine_fixes: value("Enabled", 1),
            keep_window_on_focus_loss: value("KeepWindowOnFocusLoss", 1),
            smooth_camera: value("SmoothCamera", 1),
            player_list_on_join: value("PlayerListOnJoin", 1),
            skip_disc_check: value("SkipDiscCheck", 1),
            unit_shadow_resolution: value("UnitShadowResolution", 64),
            keep_running_on_focus_loss: value("KeepRunningOnFocusLoss", 0),
            clip_cursor_to_window: value("ClipCursorToWindow", 0),
            unit_panel_spells: value("UnitPanelSpells", 1),
            spells_need_accepted_skills: value("SpellsNeedAcceptedSkills", 1),
        }
    }
}

/// The section of [`Music`].
pub const MUSIC_SECTION: &str = "Music";

/// The section for the built-in EI_Plugin options.
pub const EI_PLUGIN_SECTION: &str = "EIPlugin";

/// Player limit before any EIPlugin setting applies.
pub const DEFAULT_MULTIPLAYER_LIMIT: u8 = 6;

/// Who can pause and resume a hosted multiplayer game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MultiplayerPause {
    /// The game's pause rules.
    #[default]
    Original,
    /// The host can pause and resume; both actions are announced.
    Host,
    /// All players can pause and resume; both actions are announced.
    Everyone,
    /// Ignore new pause requests. A paused game can always resume.
    Disabled,
}

impl MultiplayerPause {
    fn from_ini(value: i32) -> Self {
        match value {
            1 => Self::Host,
            2 => Self::Everyone,
            3 => Self::Disabled,
            _ => Self::Original,
        }
    }
}

/// `[Music]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Music {
    /// `Flac`: a track plays from its `.flac` when there is one; 0 leaves the game's stream code untouched. Default 1.
    pub flac: bool,
}

/// The section of [`DebugChecks`].
pub const DEBUG_SECTION: &str = "Debug";

/// `[Debug]`: checks for finding engine defects, off by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugChecks {
    /// `SectorMapCheck`: nonzero looks for a deleted unit's entries left in the sector map after each removal and
    /// zone reset, logs them and takes them out. Default 0.
    pub sector_map_check: u32,
}

/// Everything eix.ini sets; a missing file or key takes the defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EixIni {
    /// `[EngineFixes]`.
    pub fixes: FixSettings,
    /// `[AutoPause]`.
    pub auto_pause: Triggers,
    /// `[Music]`.
    pub music: Music,
    /// `[Encumbrance]`.
    pub encumbrance: encumbrance::Settings,
    /// `[EIPlugin] AutoAim`: aim at the head in attack orders without a chosen body part and in attacks that units
    /// under the party AI (party, added by a script, charmed) start on their own. Default 0.
    pub auto_aim: bool,
    /// `[EIPlugin] Scripts`: register the commands specific to EIPlugin. Default 1.
    pub plugin_scripts: bool,
    /// `[EIPlugin] Test`: register the experimental script commands.
    pub plugin_test: bool,
    /// `[EIPlugin] LegacyScripts`: use EIPlugin semantics for shared commands.
    pub legacy_scripts: bool,
    /// `[EIPlugin] PK`: enable player-versus-player rules. Default 0.
    pub player_killing: bool,
    /// `[EIPlugin] Briefings`: in a network game, mark a finished conversation's topic done and run its completion
    /// script on that player's computer. Default 1.
    pub briefings: bool,
    /// `[EIPlugin] Pause`: multiplayer host pause policy. Default 0.
    pub multiplayer_pause: MultiplayerPause,
    /// `[EIPlugin] NPlayers`: the preselected Max Players of a new game; at a value other than 6 the slider and
    /// portrait rows take at least 7. Default 6.
    pub multiplayer_limit: u8,
    /// `[EIPlugin] GraphGen`: regenerate the AI graph when entering a zone. Default 0.
    pub graph_gen: bool,
    /// `[EIPlugin] MasterServer`: a DNS name or IPv4 address for listing and registering public games. Empty uses the
    /// game's setting.
    pub master_server: String,
    /// `[EIPlugin] SecondMaster`: a DNS name or IPv4 address of a second master. It also receives public game
    /// announcements and supplies the list when the first is unreachable.
    pub second_master: String,
    /// `[EIPlugin] GuestSyncVars`: player variables a multiplayer guest may write for their own player.
    pub guest_sync_vars: Vec<String>,
    /// `[EIPlugin] Fixes`: the unit panel's Armor with one decimal, monster and animal skin refresh, faces and the
    /// new-hero list for figures other than human men and women, no crash on an unknown player hero. Default 1.
    pub plugin_fixes: bool,
    /// `[Debug]`.
    pub debug: DebugChecks,
}

impl Default for EixIni {
    fn default() -> Self {
        Self::read(|_, _, default| default, |_, _| None).0
    }
}

impl EixIni {
    /// The settings from `int(section, key, default)` and `text(section, key)` (`None` for a missing key), the
    /// system's profile readers on the file, and a warning for each value left out. The lists of `[AutoPause]`
    /// (`Health`, `HealthPercent`) read as text.
    pub fn read(
        int: impl Fn(&str, &str, i32) -> i32,
        text: impl Fn(&str, &str) -> Option<String>,
    ) -> (Self, Vec<String>) {
        let fixes = FixSettings::read(|key, default| int(FIXES_SECTION, key, default));
        let pause = |key| int(auto_pause::SECTION, key, 0);
        let (limits, mut warnings) = Limits::parse(
            &text(auto_pause::SECTION, auto_pause::HEALTH_KEY).unwrap_or_default(),
            &text(auto_pause::SECTION, auto_pause::PERCENT_KEY).unwrap_or_default(),
        );
        let auto_pause = Triggers {
            multiplayer: pause(auto_pause::MULTIPLAYER_KEY) != 0,
            limits,
            enemy_sighted: pause(auto_pause::SIGHTED_KEY) != 0,
            enemy_aggro: pause(auto_pause::AGGRO_KEY) != 0,
            enemy_dead: pause(auto_pause::DEAD_KEY) != 0,
        };
        let music = Music {
            flac: int(MUSIC_SECTION, "Flac", 1) != 0,
        };
        let d = encumbrance::Settings::default();
        let load = |key, default: u32| int(encumbrance::SECTION, key, default.cast_signed());
        let (encumbrance, more) = encumbrance::Settings::from_values(
            load(encumbrance::ENABLED_KEY, u32::from(d.enabled)),
            load(encumbrance::RUN_SLOPE_KEY, d.run_slope),
            load(encumbrance::WALK_SLOPE_KEY, d.walk_slope),
            load(encumbrance::MIN_SPEED_KEY, d.min_speed),
            load(encumbrance::RUN_DRAIN_KEY, d.run_drain),
        );
        warnings.extend(more);
        let player_limit = int(
            EI_PLUGIN_SECTION,
            "NPlayers",
            i32::from(DEFAULT_MULTIPLAYER_LIMIT),
        );
        let multiplayer_limit = match u8::try_from(player_limit) {
            Ok(limit @ 1..=12) => limit,
            _ => {
                warnings.push(format!(
                    "[EIPlugin] NPlayers={player_limit} is outside 1..=12"
                ));
                DEFAULT_MULTIPLAYER_LIMIT
            }
        };
        let mut parse_master = |key, master: String| {
            let master = master.trim();
            if master
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
            {
                master.to_owned()
            } else {
                warnings.push(format!(
                    "[EIPlugin] {key} must be a DNS name or IPv4 address"
                ));
                String::new()
            }
        };
        let master_server = parse_master(
            "MasterServer",
            text(EI_PLUGIN_SECTION, "MasterServer").unwrap_or_default(),
        );
        let second_master = match text(EI_PLUGIN_SECTION, "SecondMaster") {
            Some(master) => parse_master("SecondMaster", master),
            None if int(EI_PLUGIN_SECTION, "NewMaster", 0) != 0 => "hat.gipat.ru".to_owned(),
            None => String::new(),
        };
        let legacy_scripts = int(EI_PLUGIN_SECTION, "LegacyScripts", 0) != 0;
        let mut guest_sync_vars = Vec::new();
        for name in text(EI_PLUGIN_SECTION, "GuestSyncVars")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
        {
            if name.is_empty() {
                continue;
            }
            if !crate::ei_plugin::guest_sync_name(name.as_bytes()) {
                warnings.push(format!("[EIPlugin] Invalid GuestSyncVars name: {name}"));
                continue;
            }
            if guest_sync_vars.iter().any(|entry| entry == name) {
                continue;
            }
            if guest_sync_vars.len() == crate::ei_plugin::GUEST_SYNC_MAX_VARIABLES {
                warnings.push("[EIPlugin] GuestSyncVars allows at most 64 names".to_owned());
                break;
            }
            guest_sync_vars.push(name.to_owned());
        }
        let debug = DebugChecks {
            sector_map_check: int(DEBUG_SECTION, "SectorMapCheck", 0).cast_unsigned(),
        };
        (
            Self {
                fixes,
                auto_pause,
                music,
                encumbrance,
                auto_aim: int(EI_PLUGIN_SECTION, "AutoAim", 0) != 0,
                plugin_scripts: int(EI_PLUGIN_SECTION, "Scripts", 1) != 0,
                plugin_test: int(EI_PLUGIN_SECTION, "Test", i32::from(!legacy_scripts)) != 0,
                legacy_scripts,
                player_killing: int(EI_PLUGIN_SECTION, "PK", 0) != 0,
                briefings: int(EI_PLUGIN_SECTION, "Briefings", 1) != 0,
                multiplayer_pause: MultiplayerPause::from_ini(int(EI_PLUGIN_SECTION, "Pause", 0)),
                multiplayer_limit,
                graph_gen: int(EI_PLUGIN_SECTION, "GraphGen", 0) != 0,
                master_server,
                second_master,
                guest_sync_vars,
                plugin_fixes: int(EI_PLUGIN_SECTION, "Fixes", 1) != 0,
                debug,
            },
            warnings,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_script_defaults_keep_experimental_commands_opt_in() {
        let default = EixIni::default();
        assert!(default.plugin_scripts && default.plugin_test);
        let legacy = with(EI_PLUGIN_SECTION, "LegacyScripts", 1);
        assert!(legacy.legacy_scripts && legacy.plugin_scripts && !legacy.plugin_test);
        assert_eq!(
            with(EI_PLUGIN_SECTION, "NewMaster", 1).second_master,
            "hat.gipat.ru"
        );
    }

    #[test]
    fn explicit_second_master_overrides_new_master() {
        for value in ["", "alt.example", "not a host"] {
            let (ini, warnings) = EixIni::read(
                |_, key, default| if key == "NewMaster" { 1 } else { default },
                |_, key| (key == "SecondMaster").then(|| value.to_owned()),
            );
            if value == "not a host" {
                assert!(ini.second_master.is_empty());
                assert_eq!(warnings.len(), 1);
            } else {
                assert_eq!(ini.second_master, value);
                assert!(warnings.is_empty());
            }
        }
    }

    /// eix.ini with the one value `section` / `key` = `value`.
    fn with(section: &str, key: &str, value: i32) -> EixIni {
        EixIni::read(
            |s, k, default| {
                if s.eq_ignore_ascii_case(section) && k.eq_ignore_ascii_case(key) {
                    value
                } else {
                    default
                }
            },
            |_, _| None,
        )
        .0
    }

    /// eix.ini with the one text value `section` / `key` = `value`, and the warnings.
    fn with_text(section: &str, key: &str, value: &str) -> (EixIni, Vec<String>) {
        EixIni::read(
            |_, _, default| default,
            |s, k| {
                if s.eq_ignore_ascii_case(section) && k.eq_ignore_ascii_case(key) {
                    Some(value.to_owned())
                } else {
                    None
                }
            },
        )
    }

    #[test]
    fn no_file_gives_the_defaults() {
        let none = EixIni::default();
        assert_eq!(none, EixIni::default());
        let f = none.fixes;
        assert_eq!(
            (
                f.engine_fixes,
                f.keep_window_on_focus_loss,
                f.smooth_camera,
                f.player_list_on_join,
                f.skip_disc_check,
                f.unit_panel_spells,
                f.spells_need_accepted_skills
            ),
            (1, 1, 1, 1, 1, 1, 1)
        );
        assert_eq!(
            (
                f.unit_shadow_resolution,
                f.keep_running_on_focus_loss,
                f.clip_cursor_to_window
            ),
            (64, 0, 0)
        );
        assert!(!none.auto_pause.any());
    }

    #[test]
    fn auto_aim_is_opt_in() {
        assert!(!EixIni::default().auto_aim);
        assert!(!with("CONFIG", "AutoAim", 1).auto_aim);
        assert!(with(EI_PLUGIN_SECTION, "AutoAim", 1).auto_aim);
    }

    #[test]
    fn each_switch_reads_its_own_key() {
        let fixes = |key, value| with(FIXES_SECTION, key, value).fixes;
        assert_eq!(fixes("Enabled", 0).engine_fixes, 0);
        assert_eq!(
            fixes("KeepWindowOnFocusLoss", 0).keep_window_on_focus_loss,
            0
        );
        assert_eq!(fixes("SmoothCamera", 0).smooth_camera, 0);
        assert_eq!(fixes("PlayerListOnJoin", 0).player_list_on_join, 0);
        assert_eq!(fixes("SkipDiscCheck", 0).skip_disc_check, 0);
        assert_eq!(
            fixes("UnitShadowResolution", 256).unit_shadow_resolution,
            256
        );
        assert_eq!(
            fixes("KeepRunningOnFocusLoss", 1).keep_running_on_focus_loss,
            1
        );
        assert_eq!(fixes("ClipCursorToWindow", 1).clip_cursor_to_window, 1);
        assert_eq!(fixes("UnitPanelSpells", 0).unit_panel_spells, 0);
        assert_eq!(fixes("SmoothCamera", 0).unit_panel_spells, 1);
        assert_eq!(
            fixes("SpellsNeedAcceptedSkills", 0).spells_need_accepted_skills,
            0
        );
    }

    #[test]
    fn a_negative_switch_is_on_and_keeps_its_bits() {
        assert_eq!(
            with(FIXES_SECTION, "SmoothCamera", -1).fixes.smooth_camera,
            u32::MAX
        );
    }

    #[test]
    fn auto_pause_multiplayer_only_opts_in_the_host() {
        for enabled in [false, true] {
            let triggers = with("AutoPause", "Multiplayer", i32::from(enabled)).auto_pause;
            assert!(!triggers.any());
            assert!(triggers.applies_to(false, false));
            assert!(!triggers.applies_to(true, false));
            assert!(!triggers.applies_to(false, true));
            assert_eq!(triggers.applies_to(true, true), enabled);
        }
        let defaults = with("AutoPause", "EnemyDead", 1).auto_pause;
        assert!(!defaults.applies_to(true, true));
    }

    #[test]
    fn auto_pause_reads_its_section() {
        let (ini, warnings) = with_text("AutoPause", "HealthPercent", "75, 50,x,10");
        assert_eq!(ini.auto_pause.limits.percent.values(), [75, 50, 10]);
        assert_eq!(ini.auto_pause.limits.health.values(), Vec::<u32>::new());
        assert_eq!(
            warnings,
            ["HealthPercent entry \"x\" is not a number: left out"]
        );
        let (ini, _) = with_text("AutoPause", "Health", "40,20");
        assert_eq!(ini.auto_pause.limits.health.values(), [40, 20]);
        let (ini, _) = with_text(FIXES_SECTION, "HealthPercent", "30");
        assert!(!ini.auto_pause.limits.any());
        let pause = |key| with("AutoPause", key, 1).auto_pause;
        let t = pause("EnemySighted");
        assert_eq!(
            (t.enemy_sighted, t.enemy_aggro, t.enemy_dead),
            (true, false, false)
        );
        let t = pause("EnemyAggro");
        assert_eq!(
            (t.enemy_sighted, t.enemy_aggro, t.enemy_dead),
            (false, true, false)
        );
        let t = pause("EnemyDead");
        assert_eq!(
            (t.enemy_sighted, t.enemy_aggro, t.enemy_dead),
            (false, false, true)
        );
        assert!(!with(FIXES_SECTION, "EnemyDead", 1).auto_pause.enemy_dead);
        let (_, warnings) = with_text("AutoPause", "Health", "-5");
        assert_eq!(warnings, ["Health entry -5 is negative: left out"]);
    }

    #[test]
    fn flac_music_is_on_unless_its_key_is_0() {
        assert!(EixIni::default().music.flac);
        assert!(!with("Music", "Flac", 0).music.flac);
        assert!(with("Music", "Flac", 2).music.flac);
        assert!(with(FIXES_SECTION, "Flac", 0).music.flac);
    }

    #[test]
    fn the_sector_map_check_is_off_unless_its_key_is_set() {
        assert_eq!(EixIni::default().debug.sector_map_check, 0);
        assert_eq!(with("Debug", "SectorMapCheck", 1).debug.sector_map_check, 1);
        assert_eq!(
            with(FIXES_SECTION, "SectorMapCheck", 1)
                .debug
                .sector_map_check,
            0
        );
    }

    #[test]
    fn encumbrance_is_its_own_section() {
        assert_eq!(
            EixIni::default().encumbrance,
            encumbrance::Settings::default()
        );
        assert!(with("Encumbrance", "Enabled", 1).encumbrance.enabled);
        assert!(!with(FIXES_SECTION, "Enabled", 1).encumbrance.enabled);
        assert_eq!(
            with("Encumbrance", "RunSlope", 30).encumbrance.run_slope,
            30
        );
        let (ini, warnings) = EixIni::read(
            |s, k, d| {
                if s == "Encumbrance" && k == "RunSlope" {
                    150
                } else {
                    d
                }
            },
            |_, _| None,
        );
        assert_eq!(ini.encumbrance.run_slope, 20);
        assert_eq!(warnings, ["RunSlope 150 is not 0 to 100: 20"]);
    }
}
