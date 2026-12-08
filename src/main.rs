mod map;
mod pairing;

use std::{error::Error, path::Path};

use crate::map::domain::model::Map;
use crate::map::infrastructure::{load_map_module, serve_camera_controls};
use crate::pairing::infrastructure::load_pairing_module;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let Some(map) = arguments.next() else {
        return Err("usage: roleparty-screen <map>".into());
    };

    let config_directory = dirs::config_dir().ok_or("no config directory available")?.join("roleparty");
    let pairing_module = load_pairing_module(config_directory);

    let tables = pairing_module.find_tables.invoke()?;

    if let Some(found_table) = tables.iter().find(|table| table.known).or(tables.first()) {
        pairing_module.pair_table.invoke(&found_table.table);

        let window = ScreenWindow::new()?;
        window.set_map(slint::Image::load_from_path(Path::new(&map))?);

        let runtime = tokio::runtime::Runtime::new()?;
        let map_module = load_map_module(&runtime, found_table.table.address, found_table.table.fingerprint.parse()?);

        let map_content = std::fs::read(&map)?;
        map_module.share_map.invoke(Map { content: map_content });

        serve_camera_controls(&window, &map_module);

        window.run()?;
    } else {
        Err("No table found")?;
    }

    Ok(())
}
