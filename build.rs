use std::collections::HashMap;

fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_edition((1, 19))
        .with_library_paths(HashMap::from([("roleparty-ui".to_string(), roleparty_ui::ui_path())]));
    slint_build::compile_with_config("ui/screen.slint", config).unwrap();
}
