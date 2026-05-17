use crate::AppWindow;
use std::path::Path;
use slint::{ComponentHandle, Image, SharedString, ToSharedString};

pub fn setup(ui: &AppWindow) {
    let default_map_path = Path::new("ui/assets/maps/display_Ascent.png");
    ui.set_currentMapImage(
        Image::load_from_path(&default_map_path)
            .expect("Error loading image")
    );

    ui.set_currentMapName(SharedString::from("Ascent"));
}