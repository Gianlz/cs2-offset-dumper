use std::fs::{self, File, OpenOptions};
use std::path::Path;
use anyhow::{anyhow, Context, Result};
use log::{debug, info, warn};
use nix::unistd::Uid;

#[derive(Debug)]
pub struct Process {
    pub pid: i32,
    pub mem_file: File,
}

impl Process {
    /// Attempt to attach to a process by name.
    /// This requires root privileges to read/write /proc/pid/mem freely.
    pub fn new(name: &str) -> Result<Self> {
        // 1. Check for root privileges first
        if !Uid::effective().is_root() {
            return Err(anyhow!("Root privileges required to attach to process memory. Please run with sudo."));
        }

        // 2. Find Process ID
        let pid = Self::find_pid(name).context(format!("Failed to find process '{}'", name))?;
        info!("Found {} with PID: {}", name, pid);

        // 3. Open memory file safely
        let mem_path = format!("/proc/{}/mem", pid);
        let mem_file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&mem_path)
            .context(format!("Failed to open {}", mem_path))?;
        
        info!("Successfully attached to process memory");

        Ok(Self {
            pid,
            mem_file,
        })
    }

    /// Find a process PID by iterating over /proc directory
    fn find_pid(process_name: &str) -> Result<i32> {
        let proc_dir = fs::read_dir("/proc").context("Failed to read /proc directory")?;

        for entry in proc_dir {
            let entry = entry?;
            let path = entry.path();
            
            // Check if directory name is a number (PID)
            if let Some(file_name) = path.file_name() {
                if let Some(name_str) = file_name.to_str() {
                    if let Ok(pid) = name_str.parse::<i32>() {
                        // Check comm file for process name
                        let comm_path = path.join("comm");
                        if comm_path.exists() {
                            match fs::read_to_string(&comm_path) {
                                Ok(comm) => {
                                    if comm.trim() == process_name {
                                        return Ok(pid);
                                    }
                                },
                                Err(_) => continue, // Ignore errors reading comm
                            }
                        }
                    }
                }
            }
        }

        Err(anyhow!("Process not found"))
    }
}
