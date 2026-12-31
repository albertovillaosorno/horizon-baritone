fn baritone_click_mouse(game: &mut crate::game::Game<'_>, button: winit::event::MouseButton, pressed: bool) {
    if pressed {
        crate::game::baritone::click_press(game);
    } else {
        let key = horizon_client::keybinds::mouse_name(button);
        crate::game::baritone::click_key(game, &key, false);
    }
}
