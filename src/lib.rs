//! Holdfast — first-person hands and held-item animations for Horizon.
//!
//! A clean-room Horizon implementation at Punchy's bar: animated arms, held
//! items with weight, 3D held blocks, inspect, settings and more. The animation
//! maths are adapted from Hold My Items 5.1.1 (CC0) through the MIT-licensed
//! Horizon-HoldMyItems Rust port; see `licenses/` and `README.md`.

mod classify;
mod hmi;
mod menu;
mod render;
mod state;
mod translations;

use mod_api::{
    CameraShakeEvent, ClickInput, ClientClickInputEvent, ClientHost, ClientSetupEvent,
    ClientTickPreEvent, Flow, Hooks, KeyRegistration, RegistrationContext, Registrar,
    RenderFramePreEvent, RenderHandEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent,
};

#[derive(Default)]
pub struct Holdfast;

/// Called by the `swing_hand` mixin whenever any hand starts a swing.
pub fn holdfast_on_swing(main_hand: bool) {
    state::note_swing(main_hand);
}

#[mod_api::horizon_mod]
impl Hooks for Holdfast {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let inspect = KeyRegistration::new("inspect", "key.keyboard.c")
            .label(translations::KEY_INSPECT)
            .category(translations::KEY_CATEGORY);
        registrar.register_key_mapping(inspect);
        let menu = KeyRegistration::new(menu::MENU_KEY, menu::MENU_KEY_DEFAULT)
            .label(translations::KEY_MENU)
            .category(translations::KEY_CATEGORY);
        registrar.register_key_mapping(menu);
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _event: &mut ClientSetupEvent) {
        translations::register(host);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        menu::tick(host);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() == Some(hmi::ID) {
            menu::render(host, event.draw, event.screen.rect, event.screen.mouse);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(hmi::ID)
            && menu::click(host, event.screen.rect, event.screen.mouse, event.button)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(hmi::ID) && menu::key(event.key) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        state::on_click_input(host, event.held_repeat, &event.vanilla);
        None
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        state::frame(host, event.elapsed, event.world_partial_tick);
    }

    fn camera_shake(&self, _host: &dyn ClientHost, event: &mut CameraShakeEvent<'_>) {
        let (pitch, yaw, roll, [ox, oy, oz]) = state::camera_shake();
        event.shake.pitch += pitch;
        event.shake.yaw += yaw;
        event.shake.roll += roll;
        event.shake.offset[0] += ox;
        event.shake.offset[1] += oy;
        event.shake.offset[2] += oz;
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        render::render_hand(host, event).unwrap_or(Flow::Continue)
    }
}
