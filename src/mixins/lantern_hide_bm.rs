// LanternAnimation: a lantern held in a player's (or mannequin's)
// third-person hand is drawn by `bm_held_lantern`, so the
// item model resolver returns an empty state for it and the flat item model
// is not drawn.
fn bm_hide_lantern(
    value: ItemRenderState,
    game: &crate::game::Game<'_>,
    stack: &crate::items::ItemStack,
    display: horizon_assets::item_model::DisplayContext,
    owner: Option<&horizon_assets::item_model::OwnerState>,
) -> ItemRenderState {
    use bodymotion::glue as glue;
    if !glue::animate_lanterns() {
        return value;
    }
    // The inventory and creative pictures draw the vanilla item icon; the 3D
    // lantern is skipped there, so the icon stays visible.
    if crate::game::native_bm_anim::picture_screen(game) {
        return value;
    }
    let third_person = matches!(
        display,
        horizon_assets::item_model::DisplayContext::ThirdPersonLeftHand
            | horizon_assets::item_model::DisplayContext::ThirdPersonRightHand
    );
    let avatar = owner.is_some_and(|o| {
        o.entity_type == "minecraft:player" || o.entity_type == "minecraft:mannequin"
    });
    let listed = glue::lantern_listed(&stack.item);
    if third_person && avatar && listed {
        return ItemRenderState {
            display,
            layers: Vec::new(),
            oversized_in_gui: false,
            animated: false,
            cit_glint: None,
            hdr_tier: 0,
            hdr_light: 0,
        };
    }
    value
}
