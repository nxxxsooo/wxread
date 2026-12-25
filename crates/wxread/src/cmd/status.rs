pub fn cmd_status() -> Result<(), Box<dyn std::error::Error>> {
    println!("macOS: offline only; use an explicit --data-dir for account commands.");
    crate::cmd::paths::cmd_paths(false)
}
