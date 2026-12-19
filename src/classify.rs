//! Classifies the two held stacks into the item facts Holdfast's animation
//! maths reads. Values come from Horizon's client host queries.

use mod_api::{ClientHost, ItemResource, ItemStack, UseAnimation};

use crate::hmi::{ItemFlags, UseKind};

/// Which use pose a stack asks for, from vanilla's effective use animation.
fn use_kind(host: &dyn ClientHost, stack: &ItemStack) -> UseKind {
    match stack.use_animation(host) {
        UseAnimation::Spear => UseKind::Spear,
        UseAnimation::Bow => UseKind::Bow,
        UseAnimation::Crossbow => UseKind::Crossbow,
        UseAnimation::Trident => UseKind::Trident,
        UseAnimation::Brush => UseKind::Brush,
        UseAnimation::Spyglass => UseKind::Spyglass,
        UseAnimation::TootHorn => UseKind::TootHorn,
        UseAnimation::Block => UseKind::Block,
        UseAnimation::Drink => UseKind::Drink,
        UseAnimation::Eat => UseKind::Eat,
        _ => UseKind::None,
    }
}

/// HMI's `classify_stack`: the item's animation facts for this frame.
pub fn classify(host: &dyn ClientHost, stack: Option<&ItemStack>) -> ItemFlags {
    let Some(stack) = stack.filter(|s| s.count() > 0) else {
        return ItemFlags::empty();
    };
    let key = stack.item();
    let id = key.id(host);
    if id == "minecraft:air" || id.is_empty() {
        return ItemFlags::empty();
    }
    let mut kind = use_kind(host, stack);
    // Pairing meals and a few use-less items with the pose their name implies.
    if kind == UseKind::None {
        let short = id.strip_prefix("minecraft:").unwrap_or(&id);
        kind = match short {
            "shield" => UseKind::Block,
            "bow" => UseKind::Bow,
            "crossbow" => UseKind::Crossbow,
            "trident" => UseKind::Trident,
            "brush" => UseKind::Brush,
            "spyglass" => UseKind::Spyglass,
            "goat_horn" => UseKind::TootHorn,
            _ if short.ends_with("_spear") => UseKind::Spear,
            _ => UseKind::None,
        };
    }
    let is_block = host.item_block(key).is_some();
    let is_enchanted = ItemResource::of(stack).foil(host);
    let is_charged_crossbow = kind == UseKind::Crossbow
        && host
            .item_to_snbt(stack)
            .is_some_and(|s| s.contains("charged_projectiles") || s.contains("ChargedProjectiles"));

    ItemFlags {
        id,
        is_empty: false,
        is_block,
        is_enchanted,
        use_kind: kind,
        is_charged_crossbow,
        is_cooling_down: false,
        spear_can_damage: true,
        spear_can_dismount: true,
        spear_can_knockback: true,
        spear_hit_impact: false,
    }
}
