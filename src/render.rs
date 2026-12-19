//! Draws Holdfast's first-person arms, held items and 3D block items inside
//! Horizon's `render_hand` hook, using the pose chains the HMI maths produces.
//!
//! Horizon's hand pass only asks for the hands vanilla would draw (a bow or
//! crossbow use asks for the using hand only; a charged crossbow main hand
//! hides the off hand). HMI draws both arms from one hand pass, so the first
//! asked hand draws both and the second only suppresses vanilla's copy.
//!
//! Horizon's public item draw (`draw.item`) does not read the local player's
//! item-use state, so a bow never shows its pulled string, a crossbow never
//! shows its loading frames and food never loses a bite. Those states are
//! drawn here instead from the item's own vanilla sprites and display
//! transform, on top of the same HMI item pose.

use std::sync::{Mutex, OnceLock};

use mod_api::{
    BlockEntityDrawContext, ClientHost, Flow, Hand, ItemDisplayContext, ModelPart,
    RenderHandEvent,
};

use crate::hmi::{
    HandEvaluation, HmiParticle, ItemFlags, MatOp, ParticleBlend, ParticleSpace, UseKind,
};
use crate::state::{self, BothHands, HandView};

static ARMS: OnceLock<Mutex<[Option<ArmPair>; 2]>> = OnceLock::new();

struct ArmPair {
    right: ModelPart,
    left: ModelPart,
}

/// Replays a recorded HMI matrix as Horizon draw-pose operations.
fn replay<D: BlockEntityDrawContext + ?Sized>(draw: &mut D, ops: &[MatOp]) {
    for op in ops {
        match *op {
            MatOp::Translate(by) => draw.translate(by),
            MatOp::Rotate {
                axis,
                degrees,
                pivot,
            } => draw.rotate_about(axis, degrees, pivot),
            MatOp::Scale(by) => draw.scale(by),
        }
    }
}

/// `horizon_client::first_person::player_arm_pose(left, 0.0, 0.0)`: the
/// vanilla first-person arm's place in view space, with no equip or swing.
fn replay_arm_base<D: BlockEntityDrawContext + ?Sized>(draw: &mut D, f: f32) {
    draw.translate([f * 0.64, -0.6, -0.72]);
    draw.rotate_about([0.0, 1.0, 0.0], f * 45.0, [0.0; 3]);
    draw.translate([-f, 3.6, 3.5]);
    draw.rotate_about([0.0, 0.0, 1.0], f * 120.0, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], 200.0, [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], f * -135.0, [0.0; 3]);
    draw.translate([f * 5.6, 0.0, 0.0]);
}

fn draw_arm<D: BlockEntityDrawContext + ?Sized>(
    host: &dyn ClientHost,
    draw: &mut D,
    eval: &HandEvaluation,
    left_arm: bool,
    f: f32,
) {
    let Some((sprite, slim)) = host.local_player_arm_skin() else {
        return;
    };
    let cell = ARMS.get_or_init(|| Mutex::new([None, None]));
    let mut guard = cell.lock().unwrap_or_else(|p| p.into_inner());
    let slot = usize::from(slim);
    if guard[slot].is_none() {
        let layer = if slim {
            "minecraft:player_slim#main"
        } else {
            "minecraft:player#main"
        };
        if let Some(model) = host.bake_layer(layer) {
            let right = model.get_child("right_arm").cloned();
            let left = model.get_child("left_arm").cloned();
            if let (Some(right), Some(left)) = (right, left) {
                guard[slot] = Some(ArmPair { right, left });
            }
        }
    }
    let Some(pair) = guard[slot].as_mut() else {
        return;
    };
    let arm = if left_arm { &mut pair.left } else { &mut pair.right };
    // `first_person_arm` turns the arm 0.1 rad outwards in its rest pose.
    arm.z_rot = if left_arm { -0.1 } else { 0.1 };

    draw.push();
    replay(draw, &eval.arm_ops);
    replay_arm_base(draw, f);
    let _ = draw.model_part(arm, sprite, 0xFFFFFF);
    draw.pop();
}

/// Vanilla `display` transform (`thirdperson_righthand` / `thirdperson_lefthand`)
/// of a flat item or the bow/crossbow pulling models: raw model-space values;
/// `apply_display` mirrors translation x and rotation y/z for the left hand.
#[derive(Clone, Copy)]
struct Display {
    rotation: [f32; 3],
    translation: [f32; 3],
    scale: f32,
}

const GENERATED_RIGHT: Display = Display {
    rotation: [0.0, 0.0, 0.0],
    translation: [0.0, 3.0, 1.0],
    scale: 0.55,
};

const BOW_RIGHT: Display = Display {
    rotation: [-80.0, 260.0, -40.0],
    translation: [-1.0, -2.0, 2.5],
    scale: 0.9,
};
const BOW_LEFT: Display = Display {
    rotation: [-80.0, -280.0, 40.0],
    translation: [-1.0, -2.0, 2.5],
    scale: 0.9,
};

const CROSSBOW_RIGHT: Display = Display {
    rotation: [-90.0, 0.0, -60.0],
    translation: [2.0, 0.1, -3.0],
    scale: 0.9,
};
const CROSSBOW_LEFT: Display = Display {
    rotation: [-90.0, 0.0, 30.0],
    translation: [2.0, 0.1, -3.0],
    scale: 0.9,
};

/// `horizon_assets::item_bake::item_transform_matrix`: the display transform a
/// drawn item gets from its `ItemStackRenderState` layer, ending in the
/// `-0.5` centring so model corners `0..1` sit around the pose origin.
fn apply_display<D: BlockEntityDrawContext + ?Sized>(draw: &mut D, d: Display, left: bool) {
    // The JSON display translation is in 1/16-block units (`ItemTransform.decode`).
    let [tx, ty, tz] = d.translation.map(|v| v / 16.0);
    let tx = if left { -tx } else { tx };
    let ry = if left { -d.rotation[1] } else { d.rotation[1] };
    let rz = if left { -d.rotation[2] } else { d.rotation[2] };
    draw.translate([tx, ty, tz]);
    // `quaternion_xyz(x, y, z)` is Rx * Ry * Rz, so apply X, then Y, then Z.
    draw.rotate_about([1.0, 0.0, 0.0], d.rotation[0], [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], ry, [0.0; 3]);
    draw.rotate_about([0.0, 0.0, 1.0], rz, [0.0; 3]);
    draw.scale([d.scale, d.scale, d.scale]);
    draw.translate([-0.5, -0.5, -0.5]);
}

/// One `item/generated` sprite lying in the extruded item's front and back
/// planes (`z` 7.5..8.5 texels, see `extrude_layer`), cropped to the model-space
/// rectangle `[x0, x1] x [y0, y1]` (x right, y up, both 0..1; sprite v is
/// flipped since textures run top-down). A missing sprite draws nothing.
fn sprite_quads<D: BlockEntityDrawContext + ?Sized>(
    draw: &mut D,
    sprite: &str,
    rect: [f32; 4],
) -> bool {
    let [x0, y0, x1, y1] = rect;
    let u0 = x0 * 16.0;
    let u1 = x1 * 16.0;
    let v_top = (1.0 - y1) * 16.0;
    let v_bot = (1.0 - y0) * 16.0;
    // One flat face, two-sided: `draw.quad`'s static vertices carry no cull
    // (`normal[3] == 0`). A back face at the extruded model's 1px other plane
    // showed a mirrored, offset copy of the sprite through the transparent
    // margins and bite edges, so it is deliberately left out.
    let zf = 8.5 / 16.0;
    let front = [
        [x0, y1, zf],
        [x0, y0, zf],
        [x1, y0, zf],
        [x1, y1, zf],
    ];
    draw.quad(sprite, front, [u0, v_top, u1, v_bot], 0x00FF_FFFF)
}

/// Draws a full flat sprite under the item pose and its display transform.
fn draw_flat_sprite<D: BlockEntityDrawContext + ?Sized>(
    draw: &mut D,
    sprite: &str,
    eval: &HandEvaluation,
    left: bool,
    display: Display,
) -> bool {
    draw.push();
    replay(draw, &eval.item_ops);
    apply_display(draw, display, left);
    let ok = sprite_quads(draw, sprite, [0.0, 0.0, 1.0, 1.0]);
    draw.pop();
    ok
}

/// The bite silhouette of a flat food sprite: pieces of `[0,1]^2` left after
/// `stage` bites taken from the top-right. Empty once the food is eaten away.
fn bite_pieces(stage: i32) -> &'static [[f32; 4]] {
    const FIRST: &[[f32; 4]] = &[
        [0.0, 0.0, 1.0, 0.56],
        [0.0, 0.56, 0.62, 1.0],
    ];
    const SECOND: &[[f32; 4]] = &[
        [0.0, 0.0, 0.78, 0.50],
        [0.0, 0.50, 0.42, 1.0],
    ];
    const THIRD: &[[f32; 4]] = &[
        [0.0, 0.0, 0.46, 0.42],
        [0.0, 0.42, 0.24, 0.86],
    ];
    match stage {
        1 => FIRST,
        2 => SECOND,
        3 => THIRD,
        _ => &[],
    }
}

fn draw_eaten_food<D: BlockEntityDrawContext + ?Sized>(
    draw: &mut D,
    flags: &ItemFlags,
    eval: &HandEvaluation,
    left: bool,
    stage: i32,
) -> bool {
    let sprite = format!("item/{}", flags.short_name());
    let display = GENERATED_RIGHT;
    let pieces = bite_pieces(stage);
    draw.push();
    replay(draw, &eval.item_ops);
    apply_display(draw, display, left);
    let mut any = false;
    for piece in pieces {
        any |= sprite_quads(draw, &sprite, *piece);
    }
    draw.pop();
    any
}

/// Places a 3D held block under the HMI item pose (the block chain from
/// `HeldItemRendererMixin` lines 500-584). Shared by item drawing and the
/// item-space glow particles so both sit in the same block frame.
fn block_chain<D: BlockEntityDrawContext + ?Sized>(draw: &mut D, view: &HandView) {
    let l = if view.left { -1.0f32 } else { 1.0f32 };
    draw.translate([0.22 * l, 0.25, 0.2]);
    let short = view.flags.short_name();
    if short.contains("torch") || view.flags.is_lantern() || short == "frogspawn" {
        draw.translate([-0.05 * l, 0.0, 0.0]);
        draw.scale([1.75, 1.75, 1.75]);
    } else {
        draw.translate([-0.25 * l, -0.05, 0.0]);
    }
    if view.left {
        draw.translate([-0.3, 0.0, 0.0]);
    }
    draw.scale([0.3, 0.3, 0.3]);
    draw.translate([-0.9 * l, -0.45, -0.7]);
}

/// Draws the held item under the HMI item pose, adding the use states that
/// `draw.item` cannot express (bow string pull, crossbow loading frames, food
/// bites and drinking).
fn draw_item<D: BlockEntityDrawContext + ?Sized>(
    host: &dyn ClientHost,
    draw: &mut D,
    view: &HandView,
) {
    let Some(stack) = view.stack.as_ref() else {
        return;
    };
    let flags = &view.flags;
    let eval = &view.eval;
    let left = view.left;
    let display_ctx = if left {
        ItemDisplayContext::ThirdPersonLeftHand
    } else {
        ItemDisplayContext::ThirdPersonRightHand
    };
    let seed = if left { 1 } else { 2 };
    let using = view.using;

    // Bow draw: vanilla swaps to `bow_pulling_0..2` by `use_duration`.
    if flags.use_kind == UseKind::Bow
        && let Some(u) = using
    {
        let sprite = if u.ticks_used >= 18 {
            "item/bow_pulling_2"
        } else if u.ticks_used >= 13 {
            "item/bow_pulling_1"
        } else {
            "item/bow_pulling_0"
        };
        let display = if left { BOW_LEFT } else { BOW_RIGHT };
        if draw_flat_sprite(draw, sprite, eval, left, display) {
            return;
        }
    }

    // Crossbow loading: `crossbow/pull` = ticks used / 25; a loaded crossbow
    // already has its `charged_projectiles` and uses the normal item draw.
    if flags.use_kind == UseKind::Crossbow
        && !flags.is_charged_crossbow
        && let Some(u) = using
    {
        let pull = u.ticks_used as f32 / 25.0;
        let sprite = if pull >= 0.96 {
            "item/crossbow_pulling_2"
        } else if pull >= 0.58 {
            "item/crossbow_pulling_1"
        } else {
            "item/crossbow_pulling_0"
        };
        let display = if left { CROSSBOW_LEFT } else { CROSSBOW_RIGHT };
        if draw_flat_sprite(draw, sprite, eval, left, display) {
            return;
        }
    }

    // Eating: a flat food sprite loses bites taken from the top-right and is
    // gone for the last moments before the use completes.
    if flags.use_kind == UseKind::Eat
        && let Some(u) = using
    {
        let duration = u.duration() as f32;
        let progress = (u.ticks_used as f32 / duration).clamp(0.0, 1.0);
        let stage = if progress >= 0.92 {
            4
        } else if progress >= 0.70 {
            3
        } else if progress >= 0.46 {
            2
        } else if progress >= 0.22 {
            1
        } else {
            0
        };
        if stage > 0 {
            if stage == 4 {
                return;
            }
            if draw_eaten_food(draw, flags, eval, left, stage) {
                return;
            }
        }
    }

    // 3D block items: the block's own model, placed as HMI places a held block.
    if eval.render_as_3d_block
        && let Some(block) = host.item_block(stack.item())
    {
        draw.push();
        replay(draw, &eval.item_ops);
        block_chain(draw, view);
        let _ = draw.block(block, &[]);
        draw.pop();
        return;
    }

    draw.push();
    replay(draw, &eval.item_ops);
    // Drinking: the bottle empties as the use progresses.
    if flags.use_kind == UseKind::Drink
        && let Some(u) = using
    {
        let progress = (u.ticks_used as f32 / u.duration() as f32).clamp(0.0, 1.0);
        let s = 1.0 - 0.35 * progress;
        draw.scale([s, s, s]);
    }
    let _ = draw.item(stack, display_ctx, None, seed);
    draw.pop();
}

/// One camera-facing sprite quad centred on the current origin (`half` in
/// block units). `tint` is 0xRRGGBB; the sprite's own alpha is the shape.
fn billboard<D: BlockEntityDrawContext + ?Sized>(
    draw: &mut D,
    sprite: &str,
    half: f32,
    tint: u32,
) -> bool {
    let corners = [
        [-half, half, 0.0],
        [-half, -half, 0.0],
        [half, -half, 0.0],
        [half, half, 0.0],
    ];
    draw.quad(sprite, corners, [0.0, 0.0, 16.0, 16.0], tint & 0x00FF_FFFF)
}

/// Draws HMI's first-person particles: item-space glow around light-emitting
/// held items (torch, lantern, lava bucket, ...), and view-space firefly /
/// petal / leaf-litter bursts after a flower-like item swings.
///
/// The public hand draw has no additive blend or per-vertex alpha, so these
/// use the sprite's own alpha through `draw.quad` and unlit full-bright for
/// the glow and fireflies; the shape is HMI's, the blend is cutout-like.
fn draw_particles<D: BlockEntityDrawContext + ?Sized>(
    host: &dyn ClientHost,
    draw: &mut D,
    views: &BothHands,
) {
    let particles = state::particles_snapshot();
    if particles.is_empty() {
        return;
    }
    // The glow lifecycle keeps the just-expired copy and the newly spawned one
    // in the list on every frame; draw one glow per hand (the newest) and every
    // burst particle.
    let mut glow_drawn = [false, false];
    for p in particles.iter().rev() {
        match p.space {
            ParticleSpace::Item => {
                let idx = usize::from(!p.main_hand);
                if glow_drawn[idx] {
                    continue;
                }
                glow_drawn[idx] = true;
                draw_item_particle(host, draw, views, p);
            }
            ParticleSpace::Screen => draw_screen_particle(draw, p),
        }
    }
}

fn draw_item_particle<D: BlockEntityDrawContext + ?Sized>(
    host: &dyn ClientHost,
    draw: &mut D,
    views: &BothHands,
    p: &HmiParticle,
) {
    let view = if p.main_hand { &views.main } else { &views.off };
    let Some(stack) = view.stack.as_ref() else {
        return;
    };
    if view.eval.effective_empty {
        return;
    }
    let is_3d = view.eval.render_as_3d_block && host.item_block(stack.item()).is_some();
    draw.push();
    replay(draw, &view.eval.item_ops);
    if is_3d {
        block_chain(draw, view);
    }
    draw.translate([p.x, p.y, p.z]);
    draw.scale([p.scale, p.scale, p.scale]);
    // Glow from HMI is additive; the public quad draws full-bright instead.
    draw.unlit(true);
    let _ = billboard(draw, p.sprite, 0.12, p.tint_rgb);
    draw.unlit(false);
    draw.pop();
}

fn draw_screen_particle<D: BlockEntityDrawContext + ?Sized>(draw: &mut D, p: &HmiParticle) {
    let unlit = p.blend == ParticleBlend::Additive || p.sprite == "particle/firefly";
    draw.push();
    draw.translate([p.x, p.y, p.z]);
    draw.scale([p.scale, p.scale, p.scale]);
    if unlit {
        draw.unlit(true);
    }
    let _ = billboard(draw, p.sprite, 0.14, p.tint_rgb);
    if unlit {
        draw.unlit(false);
    }
    draw.pop();
}

fn draw_one<D: BlockEntityDrawContext + ?Sized>(
    host: &dyn ClientHost,
    draw: &mut D,
    view: &HandView,
    invisible: bool,
) {
    let f = if view.left { -1.0f32 } else { 1.0f32 };
    if !invisible && view.eval.render_arm {
        draw_arm(host, draw, &view.eval, view.left, f);
    }
    if !view.eval.effective_empty && view.stack.is_some() {
        draw_item(host, draw, view);
    }
}

/// Draws one hand. Returns `Some(Flow)` when Holdfast takes the hand over, or
/// `None` to leave the vanilla hand where it is (maps, scoping, disabled, no
/// world).
pub fn render_hand(host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Option<Flow> {
    let hand = event.render.hand;
    let partial = event.render.partial;
    let views = state::evaluate_both(host, partial)?;
    // The first hand Horizon asks for draws both arms; the second only keeps
    // vanilla's copy out. Main is asked first in `Hand::BOTH`.
    let first = match hand {
        Hand::Main => views.shown[0],
        Hand::Off => !views.shown[0] && views.shown[1],
    };
    if !first {
        return Some(Flow::Cancel);
    }
    let invisible = host
        .local_player()
        .and_then(|p| p.entity().is_invisible(host))
        .unwrap_or(false);
    let draw = &mut *event.draw;
    draw_one(host, draw, &views.main, invisible);
    draw_one(host, draw, &views.off, invisible);
    if !invisible {
        draw_particles(host, draw, &views);
    }
    Some(Flow::Cancel)
}
