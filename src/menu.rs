//! The in-game Holdfast settings screen (F8): toggles, swing duration, defaults
//! and Done, drawn inside Horizon's own mod screen. Changes are written at
//! once to `config/holdfast.txt`.
//!
//! The panel size follows the GUI rect: its width is 90% of the screen up to
//! 420 logical pixels, and its rows shrink to fit shorter GUIs so eight rows
//! never run off the screen.

use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{ClientHost, DrawContext};

use crate::hmi::{self, Config};
use crate::state;
use crate::translations::tr;

static CLOSE: AtomicBool = AtomicBool::new(false);

pub const MENU_KEY: &str = "menu";
pub const MENU_KEY_DEFAULT: &str = "key.keyboard.f8";

const PANEL_MAX_W: f32 = 420.0;
const PANEL_MIN_W: f32 = 300.0;
const HEADER_H: f32 = 46.0;
const FOOTER_H: f32 = 38.0;
const ROWS: usize = 7;
const ROW_MIN_H: f32 = 17.0;
const ROW_MAX_H: f32 = 22.0;

const ROW_ENABLED: usize = 0;
const ROW_SPEED: usize = 1;
const ROW_BLOCKS_3D: usize = 2;
const ROW_PARTICLES: usize = 3;
const ROW_SHAKE: usize = 4;
const ROW_SOUNDS: usize = 5;
const ROW_SWORD_ALT: usize = 6;

#[derive(Clone, Copy)]
struct Layout {
    p: [f32; 4],
    row_h: f32,
}

fn layout(rect: [f32; 4]) -> Layout {
    let [sx, sy, sw, sh] = rect;
    let pw = (sw * 0.90).clamp(PANEL_MIN_W, PANEL_MAX_W);
    let min_h = HEADER_H + ROWS as f32 * ROW_MIN_H + FOOTER_H;
    let avail_h = (sh - 16.0).max(min_h);
    let row_h = ((avail_h - HEADER_H - FOOTER_H) / ROWS as f32).clamp(ROW_MIN_H, ROW_MAX_H);
    let ph = HEADER_H + ROWS as f32 * row_h + FOOTER_H;
    Layout {
        p: [sx + (sw - pw) / 2.0, sy + (sh - ph) / 2.0, pw, ph],
        row_h,
    }
}

fn row_y(l: Layout, row: usize) -> f32 {
    l.p[1] + HEADER_H + row as f32 * l.row_h
}

fn toggle_rect(l: Layout, row: usize) -> [f32; 4] {
    let y = row_y(l, row);
    let h = (l.row_h - 4.0).max(12.0);
    [l.p[0] + l.p[2] - 82.0, y + 2.0, 58.0, h]
}

fn minus_rect(l: Layout) -> [f32; 4] {
    let y = row_y(l, ROW_SPEED);
    let h = (l.row_h - 4.0).max(12.0);
    [l.p[0] + l.p[2] - 144.0, y + 2.0, 24.0, h]
}

fn plus_rect(l: Layout) -> [f32; 4] {
    let y = row_y(l, ROW_SPEED);
    let h = (l.row_h - 4.0).max(12.0);
    [l.p[0] + l.p[2] - 66.0, y + 2.0, 24.0, h]
}

fn reset_rect(l: Layout) -> [f32; 4] {
    [l.p[0] + 20.0, l.p[1] + l.p[3] - 31.0, 116.0, 22.0]
}

fn done_rect(l: Layout) -> [f32; 4] {
    [l.p[0] + l.p[2] - 20.0 - 92.0, l.p[1] + l.p[3] - 31.0, 92.0, 22.0]
}

fn hit(r: [f32; 4], m: [f32; 2]) -> bool {
    m[0] >= r[0] && m[0] <= r[0] + r[2] && m[1] >= r[1] && m[1] <= r[1] + r[3]
}

/// Draws `text` at `at`, shrinking it to fit `max_width` when a longer
/// translation would run past the panel or a button.
fn fit_text<D: DrawContext + ?Sized>(
    draw: &mut D,
    text: &str,
    at: [f32; 2],
    argb: u32,
    shadow: bool,
    max_width: f32,
) {
    let w = draw.text_width(text);
    if w <= max_width || w <= 0.0 {
        draw.text(text, at, argb, shadow);
    } else {
        let scale = (max_width / w).max(0.62);
        draw.text_scaled(text, at, argb, shadow, scale);
    }
}

fn button<D: DrawContext + ?Sized>(
    draw: &mut D,
    r: [f32; 4],
    label: &str,
    hovered: bool,
    accent: bool,
) {
    let bg = if accent {
        if hovered { 0xFF3F_8A55 } else { 0xFF31_6E45 }
    } else if hovered {
        0xFF47_4B5A
    } else {
        0xFF34_3742
    };
    draw.fill(r, bg);
    let max = (r[2] - 8.0).max(16.0);
    let w = draw.text_width(label);
    let ty = r[1] + ((r[3] - 8.0) / 2.0).max(1.0);
    if w <= max || w <= 0.0 {
        draw.text(label, [r[0] + (r[2] - w) / 2.0, ty], 0xFFFF_FFFF, false);
    } else {
        let scale = (max / w).max(0.6);
        draw.text_scaled(label, [r[0] + 4.0, ty], 0xFFFF_FFFF, false, scale);
    }
}

/// Draws the settings panel over Horizon's mod screen.
pub fn render(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    rect: [f32; 4],
    mouse: [f32; 2],
) {
    let cfg = state::config();
    let l = layout(rect);
    let [px, py, pw, ph] = l.p;

    // Labels: our own strings are translated by `translations::register`;
    // common controls reuse Minecraft's own keys, which every language has.
    let on_label = tr(host, "options.on");
    let off_label = tr(host, "options.off");
    let enabled_label = tr(host, "holdfast.menu.enabled");
    let reset_label = tr(host, "controls.reset");
    let done_label = tr(host, "gui.done");
    let subtitle = tr(host, "holdfast.menu.subtitle");
    let swing_label = tr(host, "holdfast.menu.swing_duration");
    let swing_hint = tr(host, "holdfast.menu.swing_hint");
    let blocks_label = tr(host, "holdfast.menu.blocks_3d");
    let particles_label = tr(host, "holdfast.menu.hand_particles");
    let shake_label = tr(host, "holdfast.menu.camera_shake");
    let sounds_label = tr(host, "holdfast.menu.switch_sounds");
    let sword_label = tr(host, "holdfast.menu.sword_alt");

    draw.fill(rect, 0x9900_0000);
    draw.fill([px - 2.0, py - 2.0, pw + 4.0, ph + 4.0], 0xFF4A_4E5C);
    draw.fill(l.p, 0xF01E_2028);
    draw.fill([px + 14.0, py + 7.0, 4.0, 16.0], 0xFF7A_6CFF);
    draw.text_scaled("Holdfast", [px + 24.0, py + 4.0], 0xFFFF_FFFF, true, 1.22);
    fit_text(draw, &subtitle, [px + 24.0, py + 18.0], 0xFF9A_A2B4, false, pw - 46.0);
    fit_text(draw, &swing_hint, [px + 24.0, py + 27.0], 0xFF8A93A6, false, pw - 46.0);

    let rows: [(&str, bool); ROWS] = [
        (&enabled_label, cfg.enabled),
        (&swing_label, false),
        (&blocks_label, cfg.block_render_3d),
        (&particles_label, cfg.hand_particles),
        (&shake_label, cfg.camera_shake),
        (&sounds_label, cfg.switch_sounds),
        (&sword_label, cfg.sword_counter_attack),
    ];
    let label_w = (pw - 176.0).max(80.0);
    for (row, (label, on)) in rows.iter().enumerate() {
        let y = row_y(l, row);
        let ty = y + ((l.row_h - 8.0) / 2.0).max(1.0);
        if row % 2 == 0 {
            draw.fill(
                [px + 10.0, y, pw - 20.0, (l.row_h - 1.0).max(1.0)],
                0x14FF_FFFF,
            );
        }
        fit_text(draw, label, [px + 24.0, ty], 0xFFE8_EAF0, false, label_w);
        if row == ROW_SPEED {
            let minus = minus_rect(l);
            let plus = plus_rect(l);
            button(draw, minus, "-", hit(minus, mouse), false);
            button(draw, plus, "+", hit(plus, mouse), false);
            let value = format!("{}", cfg.swing_speed);
            let w = draw.text_width(&value);
            let center = px + pw - 92.0;
            draw.text(&value, [center - w / 2.0, ty], 0xFFFF_FFFF, false);
        } else {
            let r = toggle_rect(l, row);
            let hovered = hit(r, mouse);
            let state_label = if *on { &on_label } else { &off_label };
            button(draw, r, state_label, hovered, *on);
        }
    }

    let reset = reset_rect(l);
    let done = done_rect(l);
    button(draw, reset, &reset_label, hit(reset, mouse), false);
    button(draw, done, &done_label, hit(done, mouse), true);
    let hint = "Esc / F8";
    let hw = draw.text_width(hint);
    draw.text(hint, [px + (pw - hw) / 2.0, py + ph - 24.5], 0xFF7E_8698, false);
}

/// Handles a mouse press on the settings screen; true means the click was ours.
pub fn click(host: &dyn ClientHost, rect: [f32; 4], mouse: [f32; 2], button: i32) -> bool {
    if button != 0 {
        return false;
    }
    let l = layout(rect);
    if hit(done_rect(l), mouse) {
        CLOSE.store(true, Ordering::Relaxed);
        return true;
    }
    if hit(reset_rect(l), mouse) {
        state::update_config(|cfg| *cfg = Config::default());
        state::save_config(host);
        return true;
    }
    let toggles: [(usize, fn(&mut Config) -> &mut bool); 6] = [
        (ROW_ENABLED, |c| &mut c.enabled),
        (ROW_BLOCKS_3D, |c| &mut c.block_render_3d),
        (ROW_PARTICLES, |c| &mut c.hand_particles),
        (ROW_SHAKE, |c| &mut c.camera_shake),
        (ROW_SOUNDS, |c| &mut c.switch_sounds),
        (ROW_SWORD_ALT, |c| &mut c.sword_counter_attack),
    ];
    for (row, field) in toggles {
        if hit(toggle_rect(l, row), mouse) {
            state::update_config(|cfg| {
                let b = field(cfg);
                *b = !*b;
            });
            state::save_config(host);
            return true;
        }
    }
    if hit(minus_rect(l), mouse) {
        state::update_config(|cfg| cfg.swing_speed = cfg.swing_speed.saturating_sub(1).max(4));
        state::save_config(host);
        return true;
    }
    if hit(plus_rect(l), mouse) {
        state::update_config(|cfg| cfg.swing_speed = (cfg.swing_speed + 1).min(24));
        state::save_config(host);
        return true;
    }
    // Swallow clicks on the panel so they cannot reach the world behind it.
    hit(l.p, mouse)
}

/// Handles a key while the settings screen is open; true means we consumed it.
pub fn key(key: &str) -> bool {
    if key == "key.keyboard.f8" || key == "key.keyboard.escape" {
        CLOSE.store(true, Ordering::Relaxed);
        true
    } else {
        false
    }
}

/// Runs every client tick: opens/closes the settings screen for the F8 binding
/// and applies a close requested from a screen hook (`&dyn ClientHost` there).
pub fn tick(host: &mut dyn ClientHost) {
    let close = CLOSE.swap(false, Ordering::Relaxed);
    if close && host.mod_screen() == Some(hmi::ID) {
        host.mod_screen_close(hmi::ID);
    }
    if host.consume_click(hmi::ID, MENU_KEY) {
        if host.mod_screen() == Some(hmi::ID) {
            host.mod_screen_close(hmi::ID);
        } else if host.playing() && host.mod_screen().is_none() {
            let _ = host.mod_screen_open(hmi::ID);
        }
    }
}
