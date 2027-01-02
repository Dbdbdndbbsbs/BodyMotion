// the mod `dontHoldItemsInBed`: a sleeping player (or villager) holds no item.
// `held_item_geometry` draws both hands' items, so returning an empty item
// state drops that hand's item for the frame.
fn bm_bed_items(
    value: horizon_client::item_render::ItemRenderState,
    mob: &horizon_client_lib::mobs::Mob,
) -> horizon_client::item_render::ItemRenderState {
    use bodymotion::glue as glue;
    if glue::dont_hold_items_in_bed()
        && horizon_client_lib::mobs::villager::sleep_pose(mob).is_some()
    {
        let display = value.display;
        return horizon_client::item_render::ItemRenderState {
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
