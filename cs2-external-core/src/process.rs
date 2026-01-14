use anyhow::{anyhow, Result, Context};
use log::debug;
use std::ffi::CStr;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use nix::unistd::Uid;

#[derive(Debug)]
pub struct Process {
    pub pid: i32,
    pub mem: std::fs::File,
    pub min: u64,
    pub max: u64,
    modules: Vec<Module>,
}

#[derive(Debug, Clone)]
pub struct Module {
    pub name: String,
    pub base: u64,
    pub size: u64,
}

impl Process {
    pub fn new(name: &str) -> Result<Self> {
        // Root privilege check
        if !Uid::effective().is_root() {
            return Err(anyhow!("Root privileges required to attach to process memory. Please run with sudo."));
        }

        let pid = Self::find_pid(name)?;
        let mem = OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("/proc/{}/mem", pid))?;
        
        let modules = Self::parse_maps(pid)?;

        debug!("Loaded {} modules:", modules.len());
        for m in &modules {
            debug!("  {} @ {:#X} (size: {:#X})", m.name, m.base, m.size);
        }

        let min = modules.iter().map(|m| m.base).min().unwrap_or(0);
        let max = modules
            .iter()
            .map(|m| m.base + m.size)
            .max()
            .unwrap_or(u64::MAX);

        Ok(Self {
            pid,
            mem,
            min,
            max,
            modules,
        })
    }

    fn find_pid(name: &str) -> Result<i32> {
        for entry in fs::read_dir("/proc")? {
            let entry = entry?;
            let path = entry.path();

            if let Ok(pid) = path.file_name().unwrap().to_str().unwrap().parse::<i32>() {
                let comm_path = path.join("comm");
                if let Ok(comm) = fs::read_to_string(&comm_path) {
                    if comm.trim() == name {
                        return Ok(pid);
                    }
                }
            }
        }
        Err(anyhow!("Process '{}' not found", name))
    }

    fn parse_maps(pid: i32) -> Result<Vec<Module>> {
        let maps = fs::read_to_string(format!("/proc/{}/maps", pid))?;
        let mut modules: std::collections::HashMap<String, Module> =
            std::collections::HashMap::new();

        for line in maps.lines() {
            let parts: Vec<&str> = line.splitn(6, ' ').collect();
            if parts.len() < 6 {
                continue;
            }

            let path = parts[5].trim();
            if path.is_empty() || !path.contains(".so") {
                continue;
            }

            let name = path.rsplit('/').next().unwrap_or(path).to_string();

            let addr_range: Vec<&str> = parts[0].split('-').collect();
            if addr_range.len() != 2 {
                continue;
            }
            let start = u64::from_str_radix(addr_range[0], 16)?;
            let end = u64::from_str_radix(addr_range[1], 16)?;

            modules
                .entry(name.clone())
                .and_modify(|m| {
                    m.base = m.base.min(start);
                    m.size = end.max(m.base + m.size) - m.base.min(start);
                })
                .or_insert(Module {
                    name,
                    base: start,
                    size: end - start,
                });
        }

        Ok(modules.into_values().collect())
    }

    pub fn get_module_base(&self, name: &str) -> Option<u64> {
        self.modules
            .iter()
            .find(|m| m.name == name)
            .map(|m| m.base)
    }

    // Support both naming conventions if needed, keeping old name for compatibility
    pub fn module_base_address(&self, name: &str) -> Option<u64> {
        self.get_module_base(name)
    }

    pub fn read<T: Copy + Default>(&self, address: u64) -> Result<T> {
        self.read_opt(address).ok_or_else(|| anyhow!("Failed to read memory at {:#X}", address))
    }

    pub fn read_opt<T: Copy>(&self, address: u64) -> Option<T> {
        let size = std::mem::size_of::<T>();
        // Using uninit or zeroed buf
        let mut buf = vec![0u8; size];

        let mut file = &self.mem;
        file.seek(SeekFrom::Start(address)).ok()?;
        file.read_exact(&mut buf).ok()?;

        Some(unsafe { std::ptr::read(buf.as_ptr() as *const T) })
    }

    pub fn read_bytes(&self, address: u64, size: usize) -> Option<Vec<u8>> {
        let mut buf = vec![0u8; size];
        let mut file = &self.mem;
        file.seek(SeekFrom::Start(address)).ok()?;
        file.read_exact(&mut buf).ok()?;
        Some(buf)
    }

    pub fn write<T: Copy>(&self, address: u64, value: T) -> Result<()> {
        let size = std::mem::size_of::<T>();
        let mut buf = vec![0u8; size];
        unsafe {
            std::ptr::write(buf.as_mut_ptr() as *mut T, value);
        }

        let mut file = &self.mem;
        file.seek(SeekFrom::Start(address))?;
        file.write_all(&buf)?;
        Ok(())
    }

    pub fn read_string(&self, address: u64) -> String {
        let mut buf = vec![0u8; 256];
        let mut file = &self.mem;

        if file.seek(SeekFrom::Start(address)).is_err() {
            return String::new();
        }
        if file.read_exact(&mut buf).is_err() {
            return String::new();
        }

        CStr::from_bytes_until_nul(&buf)
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default()
    }

    pub fn scan(&self, pattern: &str, module_base: u64) -> Option<u64> {
        let module = self.modules.iter().find(|m| m.base == module_base)?;

        let chunk_size = 0x100000;
        let pattern_bytes = parse_pattern(pattern);

        for offset in (0..module.size).step_by(chunk_size) {
            let read_size = std::cmp::min(chunk_size as u64, module.size - offset) as usize;
            let Some(data) = self.read_bytes(module_base + offset, read_size) else {
                continue;
            };

            if let Some(pos) = find_pattern(&data, &pattern_bytes) {
                return Some(module_base + offset + pos as u64);
            }
        }

        None
    }

    pub fn get_relative_address(&self, address: u64, offset: u64, instruction_size: u64) -> u64 {
        if let Ok(relative) = self.read::<i32>(address + offset) {
             (address as i64 + relative as i64 + instruction_size as i64) as u64
        } else {
            0
        }
    }
}

fn parse_pattern(pattern: &str) -> Vec<Option<u8>> {
    pattern
        .split_whitespace()
        .map(|s| {
            if s == "?" || s == "??" {
                None
            } else {
                u8::from_str_radix(s, 16).ok()
            }
        })
        .collect()
}

fn find_pattern(data: &[u8], pattern: &[Option<u8>]) -> Option<usize> {
    'outer: for i in 0..data.len().saturating_sub(pattern.len()) {
        for (j, &pat) in pattern.iter().enumerate() {
            if let Some(b) = pat {
                if data[i + j] != b {
                    continue 'outer;
                }
            }
        }
        return Some(i);
    }
    None
}
