mod process;

use crate::process::Process;
use anyhow::Result;
use simplelog::{Config, LevelFilter, TermLogger, TerminalMode, ColorChoice};
use log::{error, info};

fn main() -> Result<()> {
    // Initialize logging
    TermLogger::init(
        LevelFilter::Info,
        Config::default(),
        TerminalMode::Mixed,
        ColorChoice::Auto,
    ).unwrap();

    info!("Starting CS2 External Handler...");

    // Safe attach attempts
    match Process::new("cs2") {
        Ok(proc) => {
            info!("Successfully handled process attachment!");
            info!("Process ID: {}", proc.pid);
            // Process handle is dropped here, closing the file safely
        },
        Err(e) => {
            error!("Failed to attach to process: {}", e);
            // Suggest running as root if permission denied
            if e.to_string().contains("Permission denied") || e.to_string().contains("Root privileges") {
                error!("Tip: Try running with 'sudo'");
            }
            std::process::exit(1);
        }
    }

    Ok(())
}
