// The Options screen stays hidden under the config screen while this mod's
// page in Options > Mods is open.
fn bm_screen_cover(
    game: &mut Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    operation: impl FnOnce(&mut Game<'_>, &mut horizon_client::hud::HudBatch) -> (),
) {
    if crate::game::native_bm_screen::covers(game) {
        return;
    }
    operation(game, batch);
}
