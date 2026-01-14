use anyhow::{anyhow, Result};
use log::debug;
use std::ffi::CStr;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};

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
            // Format: address perms offset dev inode pathname
            // pathname may contain spaces, so we can't just split by whitespace
            let parts: Vec<&str> = line.splitn(6, ' ').collect();
            if parts.len() < 6 {
                continue;
            }

            // The path is everything after the inode, trim leading whitespace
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

            // Update or insert module, tracking the full range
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

    pub fn module_base_address(&self, name: &str) -> Option<u64> {
        self.modules
            .iter()
            .find(|m| m.name == name)
            .map(|m| m.base)
    }

    pub fn read<T: Copy + Default>(&self, address: u64) -> T {
        self.read_opt(address).unwrap_or_default()
    }

    pub fn read_opt<T: Copy>(&self, address: u64) -> Option<T> {
        let size = std::mem::size_of::<T>();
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

    pub fn write_bytes(&self, address: u64, bytes: &[u8]) -> Result<()> {
        let mut file = &self.mem;
        file.seek(SeekFrom::Start(address))?;
        file.write_all(bytes)?;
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

        // Read module memory in chunks
        let chunk_size = 0x100000; // 1MB chunks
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
        let relative: i32 = self.read(address + offset);
        (address as i64 + relative as i64 + instruction_size as i64) as u64
    }

    pub fn get_interface_offset(&self, module_base: u64, interface_name: &str) -> Option<u64> {
        // Find CreateInterface export
        let create_interface = self.get_module_export(module_base, "CreateInterface")?;
        debug!(
            "Found export 'CreateInterface' at {:#X}",
            create_interface
        );

        // The CreateInterface function jumps to another function at +0x10
        let export_address = create_interface + 0x10;

        // Read the interface registry from the relative address
        let rel_offset: u32 = self.read(export_address + 0x03);
        let mut interface_entry: u64 = self.read(export_address + 0x07 + rel_offset as u64);
        debug!("First interface entry: {:#X}", interface_entry);

        let mut count = 0;
        while interface_entry != 0 && count < 1000 {
            count += 1;
            let name_ptr: u64 = self.read(interface_entry + 0x08);
            let name = self.read_string(name_ptr);

            if !name.is_empty() {
                debug!("  Interface: {}", name);
            }

            if name.starts_with(interface_name) {
                let vfunc_address: u64 = self.read(interface_entry);
                let rel: u32 = self.read(vfunc_address + 0x03);
                let interface_ptr = vfunc_address + 0x07 + rel as u64;
                debug!("Found interface {}: {:#X}", interface_name, interface_ptr);
                return Some(interface_ptr);
            }

            interface_entry = self.read(interface_entry + 0x10);
        }

        debug!(
            "Interface {} not found after {} entries",
            interface_name, count
        );
        None
    }

    pub fn get_module_export(&self, module_base: u64, export_name: &str) -> Option<u64> {
        debug!(
            "Looking for export '{}' in module at {:#X}",
            export_name, module_base
        );

        // Get string table (DT_STRTAB = 0x05) and symbol table (DT_SYMTAB = 0x06)
        let string_table = self.get_address_from_dynamic_section(module_base, 0x05)?;
        let mut symbol_table = self.get_address_from_dynamic_section(module_base, 0x06)?;

        debug!(
            "Dynamic: strtab={:#X}, symtab={:#X}",
            string_table, symbol_table
        );

        // Elf64_Sym size is 0x18 (24 bytes)
        let sym_entry_size = 0x18u64;
        symbol_table += sym_entry_size; // Skip first entry

        // Iterate through symbols
        while self.read::<u32>(symbol_table) != 0 {
            let st_name: u32 = self.read(symbol_table);
            let name = self.read_string(string_table + st_name as u64);

            if name == export_name {
                // st_value is at offset 0x08 in Elf64_Sym
                let sym_value: u64 = self.read(symbol_table + 0x08);
                let result = module_base + sym_value;
                debug!("Found export '{}' at {:#X}", export_name, result);
                return Some(result);
            }

            symbol_table += sym_entry_size;
        }

        debug!("Export '{}' not found", export_name);
        None
    }

    fn get_address_from_dynamic_section(&self, module_base: u64, tag: u64) -> Option<u64> {
        let dynamic_segment = self.get_segment_from_pht(module_base, 0x02)?; // PT_DYNAMIC = 2

        // p_vaddr is at offset 0x10 in Elf64_Phdr
        let p_vaddr: u64 = self.read(dynamic_segment + 0x10);
        let mut address = module_base + p_vaddr;

        loop {
            let d_tag: u64 = self.read(address);
            let d_val: u64 = self.read(address + 8);

            if d_tag == 0 {
                break;
            } // DT_NULL

            if d_tag == tag {
                return Some(d_val);
            }

            address += 16; // sizeof(Elf64_Dyn)
        }

        debug!("Tag {:#X} not found in dynamic section", tag);
        None
    }

    fn get_segment_from_pht(&self, module_base: u64, tag: u64) -> Option<u64> {
        // ELF header offsets for 64-bit
        let ph_offset: u64 = self.read(module_base + 0x20);
        let ph_entry_size: u16 = self.read(module_base + 0x36);
        let ph_num: u16 = self.read(module_base + 0x38);

        let first_entry = module_base + ph_offset;

        for i in 0..ph_num {
            let entry = first_entry + (i as u64 * ph_entry_size as u64);
            let p_type: u32 = self.read(entry);

            if p_type as u64 == tag {
                return Some(entry);
            }
        }

        debug!("Segment type {:#X} not found in PHT", tag);
        None
    }

    pub fn get_interface_function(&self, interface: u64, index: usize) -> u64 {
        let vtable: u64 = self.read(interface);
        self.read(vtable + (index * 8) as u64)
    }

    pub fn get_convar(&self, cvar_interface: u64, name: &str) -> Option<u64> {
        if cvar_interface == 0 {
            return None;
        }

        // Read the objects array at offset 0x48
        let objects: u64 = self.read(cvar_interface + 0x48);
        // Read the count at offset 160 (0xA0)
        let count: u32 = self.read(cvar_interface + 160);

        for i in 0..count as u64 {
            let object: u64 = self.read(objects + i * 16);
            if object == 0 {
                break;
            }

            let name_address: u64 = self.read(object);
            let convar_name = self.read_string(name_address);

            if convar_name == name {
                return Some(object);
            }
        }

        debug!("Convar '{}' not found", name);
        None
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
