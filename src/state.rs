//! Per-frame state for Holdfast: reads the client host, drives the HMI maths,
//! and keeps what `render_hand` needs to pose the arm and the held item.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use mod_api::{ClientHost, ConfigPath, Hand, SoundPlay};

use crate::classify::classify;
use crate::hmi::{self, Config, HandEvaluation, HmiState, ItemFlags, PlayerFrameInput};

pub struct ModState {
    pub hmi: HmiState,
    pub cfg: Config,
    pub input: PlayerFrameInput,
    pub main: ItemFlags,
    pub off: ItemFlags,
    pub attack_down: bool,
    pub use_down: bool,
    pub left_continued: bool,
    pub right_continued: bool,
    pub breaking: bool,
    pub inspect_down: bool,
    pub age_ticks: f32,
    pub map_held: bool,
    pub scoping: bool,
    /// Whether the last frame ran in a live, playing world (camera feedback).
    pub live: bool,
    config_loaded: bool,
    pub main_stack: Option<mod_api::ItemStack>,
    pub off_stack: Option<mod_api::ItemStack>,
    prev_main_id: String,
    prev_off_id: String,
    main_equip: f32,
    off_equip: f32,
    seen_frame: bool,
}

impl ModState {
    fn new() -> Self {
        Self {
            hmi: HmiState::default(),
            cfg: Config::default(),
            input: PlayerFrameInput::default(),
            main: ItemFlags::empty(),
            off: ItemFlags::empty(),
            attack_down: false,
            use_down: false,
            left_continued: false,
            right_continued: false,
            breaking: false,
            inspect_down: false,
            age_ticks: 0.0,
            map_held: false,
            scoping: false,
            live: false,
            config_loaded: false,
            main_stack: None,
            off_stack: None,
            prev_main_id: String::new(),
            prev_off_id: String::new(),
            main_equip: 0.0,
            off_equip: 0.0,
            seen_frame: false,
        }
    }

    fn reset_play(&mut self) {
        self.hmi.clear_active_swings();
        self.hmi.particles.clear();
        self.attack_down = false;
        self.use_down = false;
        self.left_continued = false;
        self.right_continued = false;
        self.breaking = false;
        self.inspect_down = false;
        self.map_held = false;
        self.scoping = false;
        self.live = false;
        self.main_stack = None;
        self.off_stack = None;
        self.prev_main_id.clear();
        self.prev_off_id.clear();
        self.main_equip = 0.0;
        self.off_equip = 0.0;
        self.seen_frame = false;
    }
}

static STATE: OnceLock<Mutex<ModState>> = OnceLock::new();

pub fn with_state<R>(f: impl FnOnce(&mut ModState) -> R) -> R {
    let state = STATE.get_or_init(|| Mutex::new(ModState::new()));
    let mut guard = state.lock().unwrap_or_else(|poison| poison.into_inner());
    f(&mut guard)
}

/// Queued clicks that the game turns into a natural local swing:
/// - attacks, unless an item is in use (while any item is used, left clicks
///   are ignored by the game) and unless the miss cooldown still runs;
/// - placing a block item on a targeted block (a successful use swings the
///   main hand), including the 4-tick held-use repeat.
/// Called from `client_click_input` before the tick consumes the clicks.
pub fn on_click_input(host: &dyn ClientHost, held_repeat: bool, vanilla: &mod_api::ClickInput) {
    let using_item = host.local_item_use().is_some();
    let main_stack = host.local_held_stack(Hand::Main);
    let main = classify(host, main_stack.as_ref());
    let attack = !using_item && vanilla.attack_clicks > 0 && vanilla.miss_time == 0;
    let target_block = matches!(
        host.crosshair_target(),
        Some(mod_api::CrosshairTarget::Block { .. })
    );
    let place = !using_item
        && main.is_block
        && target_block
        && (vanilla.use_clicks > 0
            || (held_repeat && vanilla.use_down && vanilla.use_delay == 0));
    if !attack && !place {
        return;
    }
    with_state(|s| {
        s.left_continued = s.attack_down;
        s.hmi.on_swing_ex(true, &main, &s.cfg, false);
    });
}

/// One swing started, with the HMI continuous-hold rule for held attack.
pub fn note_swing(main_hand: bool) {
    with_state(|s| {
        let (this, other) = if main_hand {
            (&s.main, &s.off)
        } else {
            (&s.off, &s.main)
        };
        let continuous = if main_hand {
            s.breaking || (s.attack_down && s.left_continued)
        } else {
            s.use_down && s.right_continued
        };
        if main_hand {
            s.left_continued = s.attack_down;
        } else {
            s.right_continued = s.use_down;
        }
        s.hmi.on_swing_ex(main_hand, this, &s.cfg, continuous);
        let _ = other;
    });
}

fn equip_decay(value: &mut f32, changed: bool, dt: f32) {
    if changed {
        *value = 1.0;
    } else {
        *value = (*value - dt * 5.0).max(0.0);
    }
}

/// Runs once per frame before the world is drawn: reads player state, steps the
/// HMI physics and plays the sounds the step queued.
pub fn frame(host: &mut dyn ClientHost, elapsed: Duration, partial: f32) {
    let mut sounds = Vec::new();
    {
        let Some(player) = host.local_player() else {
            with_state(|s| s.reset_play());
            return;
        };
        let playing = host.playing();
        if playing {
            load_config(host);
        }
        let dt = if host.is_paused() {
            0.0
        } else {
            elapsed.as_secs_f32().clamp(0.0, 0.05)
        };
        with_state(|s| {
            let entity = player.entity();
            let rot = host.local_rotation().unwrap_or([0.0, 0.0]);
            let (yaw, pitch) = (rot[0], rot[1]);
            let vel = entity.velocity(host).unwrap_or([0.0; 3]);
            let speed = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt() as f32;
            let y_speed = vel[1] as f32;
            let on_ground = host.local_is_on_ground();
            let pose = entity.pose(host).unwrap_or("standing");
            let in_water = entity.is_in_water(host).unwrap_or(false);
            let swimming = host.local_is_swimming();
            let sneaking = entity.is_crouching(host).unwrap_or(false)
                || entity.is_shift_key_down(host).unwrap_or(false);
            let crawling = pose == "swimming" && !in_water;

            let stack_main = host.local_held_stack(Hand::Main);
            let stack_off = host.local_held_stack(Hand::Off);
            let main = classify(host, stack_main.as_ref());
            let off = classify(host, stack_off.as_ref());
            let map_held = main.is_filled_map() || off.is_filled_map();

            let item_use = host.local_item_use();
            let using_item = item_use.is_some();
            let active_main_hand = item_use.as_ref().is_none_or(|u| u.hand == Hand::Main);
            let using_trident = using_item
                && if active_main_hand {
                    main.is_trident()
                } else {
                    off.is_trident()
                };
            let using_riptide = using_trident && in_water;

            let scoping = using_item
                && if active_main_hand {
                    main.use_kind == hmi::UseKind::Spyglass
                } else {
                    off.use_kind == hmi::UseKind::Spyglass
                };
            let inspect_down = playing && host.is_down("holdfast", "inspect");
            let attack_down = host
                .mapping_physical_down("key.attack")
                .ok()
                .flatten()
                .unwrap_or(false);
            let use_down = host
                .mapping_physical_down("key.use")
                .ok()
                .flatten()
                .unwrap_or(false);
            // HMI treats a held attack on a block as breaking; `view_hit` is the
            // crosshair's block, so this needs no private game state.
            let breaking = playing
                && !using_item
                && attack_down
                && (host.view_hit().is_some() || s.breaking);

            let main_changed = !s.prev_main_id.is_empty() && s.prev_main_id != main.id;
            let off_changed = !s.prev_off_id.is_empty() && s.prev_off_id != off.id;
            equip_decay(&mut s.main_equip, main_changed, dt);
            equip_decay(&mut s.off_equip, off_changed, dt);
            s.prev_main_id = main.id.clone();
            s.prev_off_id = off.id.clone();

            s.age_ticks += dt * 20.0;
            let input = PlayerFrameInput {
                pitch,
                yaw,
                speed,
                y_speed,
                on_ground,
                sneaking,
                swimming,
                crawling,
                climbing: host
                    .living(entity)
                    .and_then(|living| living.is_climbing(host))
                    .unwrap_or(false),
                touching_water: in_water,
                using_riptide,
                using_item,
                active_main_hand,
                inspect_held: inspect_down,
                block_breaking: breaking,
                age_ticks: s.age_ticks + partial,
                main_equip_progress: s.main_equip,
                off_equip_progress: s.off_equip,
            };

            // Track held-button continuity for the swing handler.
            if !attack_down {
                s.left_continued = false;
            }
            if !use_down {
                s.right_continued = false;
            }
            s.attack_down = attack_down;
            s.use_down = use_down;
            s.inspect_down = inspect_down;
            s.breaking = breaking;
            s.main = main;
            s.off = off;
            s.main_stack = stack_main;
            s.off_stack = stack_off;
            s.map_held = map_held;
            s.scoping = scoping;
            s.live = playing;
            s.input = input.clone();

            if playing && !map_held && !scoping && s.cfg.enabled {
                sounds = s.hmi.step_frame(dt, partial, &s.main, &s.off, &input, &s.cfg);
                // Mining repeats the main-hand swing at half its length while the
                // attack button keeps breaking a block, like the game's own loop.
                if breaking && !using_item {
                    s.hmi.on_swing_ex(true, &s.main, &s.cfg, true);
                }
                // The spear's charge animation is the game's own (see
                // `evaluate_both`); keep HMI's charge counters at zero so the
                // HMI pose cannot flash when the use ends.
                let spear_use = using_item
                    && if active_main_hand {
                        s.main.is_spear()
                    } else {
                        s.off.is_spear()
                    };
                if spear_use {
                    s.hmi.clear_spear_charge();
                }
            } else {
                s.hmi.particles.clear();
            }
            s.seen_frame = true;
        });
    }
    for snd in sounds {
        let play = SoundPlay::ui(snd.sound)
            .with_volume(snd.volume)
            .with_pitch(snd.pitch);
        host.play_local_sound(&play, 0);
    }
}

/// How long the active item use has run and how much is left (ticks).
#[derive(Clone, Copy, Debug)]
pub struct UseTiming {
    pub ticks_used: i32,
    pub ticks_remaining: i32,
}

impl UseTiming {
    /// The item's whole use duration in ticks (`getUseDuration`).
    pub fn duration(self) -> i32 {
        (self.ticks_used + self.ticks_remaining).max(1)
    }
}

/// One hand's evaluated pose and facts for drawing this frame.
pub struct HandView {
    pub eval: HandEvaluation,
    pub left: bool,
    pub flags: ItemFlags,
    pub stack: Option<mod_api::ItemStack>,
    /// Set while this hand's item is the one in use.
    pub using: Option<UseTiming>,
}

/// Both hands as HMI poses them, plus whether the vanilla hand pass will ask
/// for each hand this frame (`hands_to_render`).
pub struct BothHands {
    pub main: HandView,
    pub off: HandView,
    /// Whether Horizon's vanilla hand loop asks for the main / off hand.
    pub shown: [bool; 2],
}

/// Evaluates both hands for one frame's draw. `None` when Holdfast should
/// leave vanilla hands alone (maps, scoping, disabled, no frame yet).
pub fn evaluate_both(host: &dyn ClientHost, partial: f32) -> Option<BothHands> {
    let mut out = None;
    with_state(|s| {
        if !s.seen_frame || !s.cfg.enabled || s.map_held || s.scoping {
            return;
        }
        // Item policy: a stack on the exception list (or outside `only_namespaces`)
        // leaves the whole pair to the vanilla hand. Holdfast cannot mix one HMI
        // hand with one vanilla hand through the public hand hooks.
        let skipped = (!s.main.id.is_empty() && !s.cfg.applies_to_item(&s.main.id))
            || (!s.off.id.is_empty() && !s.cfg.applies_to_item(&s.off.id));
        if skipped {
            return;
        }
        let using = host.local_item_use();
        // A spear's right-click charge is drawn by the game's own first-person
        // spear animation: it rotates with accelerating sway and returns to
        // the normal grip when the damage window ends. The HMI 5.1.1 spear
        // pose only raises and would keep holding after damage stops, so both
        // hands are left to vanilla while a spear is in use. Idle and the
        // left-click jab still use the HMI pose.
        let spear_using = using.as_ref().is_some_and(|u| {
            if u.hand == Hand::Main {
                s.main.is_spear()
            } else {
                s.off.is_spear()
            }
        });
        if spear_using {
            return;
        }
        let main_hand_left = host.gui_options().main_hand_left;
        let main_left = main_hand_left;
        let off_left = !main_hand_left;
        let main = s.hmi.evaluate_hand(
            true,
            !main_left,
            &s.main,
            &s.off,
            partial,
            &s.input,
            &s.cfg,
        );
        let off = s.hmi.evaluate_hand(
            false,
            !off_left,
            &s.off,
            &s.main,
            partial,
            &s.input,
            &s.cfg,
        );

        // Horizon's `hands_to_render`: a bow/crossbow use only asks for the
        // using hand; a charged crossbow in the main hand hides the off hand.
        let bow_like = |id: &str| matches!(id, "minecraft:bow" | "minecraft:crossbow");
        let charged = |flags: &ItemFlags| flags.is_charged_crossbow;
        let using_hand = using.as_ref().map(|u| u.hand);
        let main_using = using.as_ref().filter(|u| u.hand == Hand::Main).map(|u| UseTiming {
            ticks_used: u.ticks_used,
            ticks_remaining: u.ticks_remaining,
        });
        let off_using = using.as_ref().filter(|u| u.hand == Hand::Off).map(|u| UseTiming {
            ticks_used: u.ticks_used,
            ticks_remaining: u.ticks_remaining,
        });
        let using_id = using_hand.map(|h| {
            if h == Hand::Main {
                s.main.id.as_str()
            } else {
                s.off.id.as_str()
            }
        });
        let shown = if !bow_like(&s.main.id) && !bow_like(&s.off.id) {
            [true, true]
        } else if using.is_none() {
            [true, !charged(&s.main)]
        } else if using_id.is_some_and(bow_like) {
            [using_hand == Some(Hand::Main), using_hand == Some(Hand::Off)]
        } else {
            [
                true,
                !(using_hand == Some(Hand::Main) && charged(&s.off)),
            ]
        };

        out = Some(BothHands {
            main: HandView {
                eval: main,
                left: main_left,
                flags: s.main.clone(),
                stack: s.main_stack.clone(),
                using: main_using,
            },
            off: HandView {
                eval: off,
                left: off_left,
                flags: s.off.clone(),
                stack: s.off_stack.clone(),
                using: off_using,
            },
            shown,
        });
    });
    out
}

/// The current HMI particle list (glow and flower/petal bursts) for the hand
/// renderer. Small: one glow per lit hand plus up to eight burst particles.
pub fn particles_snapshot() -> Vec<hmi::HmiParticle> {
    with_state(|s| s.hmi.particles.clone())
}

/// A snapshot of the live configuration.
pub fn config() -> Config {
    with_state(|s| s.cfg.clone())
}

/// Changes the live configuration; disabling Holdfast also drops active swings.
pub fn update_config(f: impl FnOnce(&mut Config)) {
    with_state(|s| {
        f(&mut s.cfg);
        if !s.cfg.enabled {
            s.hmi.clear_active_swings();
        }
    });
}

/// Reads `config/holdfast.txt` once when a world first starts ticking. Missing
/// or malformed files fall back to defaults.
pub fn load_config(host: &dyn ClientHost) {
    if with_state(|s| s.config_loaded) {
        return;
    }
    let Ok(path) = ConfigPath::new(hmi::CONFIG_FILE) else {
        return;
    };
    let cfg = match host.config_files().read(&path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => Config::from_json(&text).unwrap_or_else(|err| {
                eprintln!("holdfast: config/holdfast.txt ignored: {err}");
                Config::default()
            }),
            Err(_) => {
                eprintln!("holdfast: config/holdfast.txt is not UTF-8; using defaults");
                Config::default()
            }
        },
        Err(_) => Config::default(),
    };
    with_state(|s| {
        s.cfg = cfg;
        s.config_loaded = true;
    });
}

/// Writes the live configuration to `config/holdfast.txt`.
pub fn save_config(host: &dyn ClientHost) {
    let Ok(path) = ConfigPath::new(hmi::CONFIG_FILE) else {
        return;
    };
    let text = config().to_json();
    if let Err(err) = host.config_files().write(&path, text.as_bytes()) {
        eprintln!("holdfast: failed to write config/holdfast.txt: {err:?}");
    }
}

/// HMI camera feedback for the current frame: `(pitch, yaw, roll, offset)`.
pub fn camera_shake() -> (f32, f32, f32, [f32; 3]) {
    let mut out = (0.0, 0.0, 0.0, [0.0; 3]);
    with_state(|s| {
        if s.live && s.seen_frame && s.cfg.enabled && s.cfg.camera_shake {
            out = s.hmi.camera_shake(&s.cfg);
        }
    });
    out
}

