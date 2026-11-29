use std::path::Path;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = ScreenWindow::new()?;
    if let Some(path) = std::env::args_os().nth(1) {
        window.set_map(slint::Image::load_from_path(Path::new(&path))?);
    }
    window.run()?;
    Ok(())
}
