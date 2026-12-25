pub fn cmd_paths(json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let paths = wx_paths::AppPaths::new()?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "platform": std::env::consts::OS,
                "mode": "offline",
                "config_dir": paths.config_dir(),
                "settings_file": paths.settings_file(),
            }))?
        );
    } else {
        println!("Config: {}", paths.config_dir().display());
        println!("Settings: {}", paths.settings_file().display());
    }
    Ok(())
}
