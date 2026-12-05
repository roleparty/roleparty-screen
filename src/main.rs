mod map;
mod pairing;

use std::path::Path;

use crate::map::infrastructure::{discover_table, load_map_module, serve_camera_controls};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let Some(map) = arguments.next() else {
        return Err("usage: roleparty-screen <map>".into());
    };

    let table = discover_table()?;

    let window = ScreenWindow::new()?;
    window.set_map(slint::Image::load_from_path(Path::new(&map))?);

    let runtime = tokio::runtime::Runtime::new()?;
    let module = load_map_module(&runtime, table.address, table.fingerprint);
    serve_camera_controls(&window, &module);

    window.run()?;
    Ok(())
}
