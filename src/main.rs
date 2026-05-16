// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use std::path::Path;
use slint::Image;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let default_map_path = Path::new("ui/assets/maps/display_Ascent.png");
    ui.set_currentMap(
        Image::load_from_path(&default_map_path)
            .expect("Error loading image")
    );
    ui.run()?;

    Ok(())
}
