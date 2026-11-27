mod bars;
mod folder;
mod format;
mod icons;
mod info;
mod localize;
mod menus;
mod ops;
mod places;
mod platform;
mod settings;
mod sidebar;
mod toolbar;
mod views;
mod window;

use bk::app::{Settings, WindowGroup};
use bk::prelude::*;

use crate::info::{Info, InfoWindow};
use crate::settings::SettingsView;
use crate::window::FinderWindow;

const ID: &str = "org.malaysia.Fushi";

fn main() -> Result<(), RunError> {
    bk::i18n::use_app_language(ID);
    Application::new(ID)
        .window("Fushi", || FinderWindow)
        .options(|window| {
            window
                .size((920, 436))
                .window_style(WindowStyle::HiddenTitleBar)
        })
        .scene(Settings::new(|| SettingsView).options(|window| window.size((377, 527))))
        .scene(
            WindowGroup::for_value("info", localize::tr!("get-info"), |info: Info| {
                InfoWindow(info.0)
            })
            .options(|window| window.size((265, 600))),
        )
        .commands(menus::commands())
        .run()
}
