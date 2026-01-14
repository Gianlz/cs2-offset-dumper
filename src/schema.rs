use log::{debug, warn};
use std::collections::HashMap;

use crate::process::Process;

pub struct Schema {
    scopes: HashMap<String, ModuleScope>,
}

impl Schema {
    pub fn new(process: &Process, schema_module: u64) -> Option<Self> {
        let schema_system = process.scan(
            "48 8D 3D ? ? ? ? E8 ? ? ? ? 48 8B BD ? ? ? ? 31 F6 E8 ? ? ? ? E9",
            schema_module,
        )?;
        let schema_system = process.get_relative_address(schema_system, 3, 7);

        debug!("Schema system at: {:#X}", schema_system);

        let type_scopes_len: i32 = process.read(schema_system + 0x1F0);
        let type_scopes_vec: u64 = process.read(schema_system + 0x1F8);

        debug!(
            "Type scopes: count={}, vec={:#X}",
            type_scopes_len, type_scopes_vec
        );

        let mut scopes = HashMap::new();
        for i in 0..type_scopes_len as u64 {
            let type_scope_address = process.read(type_scopes_vec + (i * 8));
            let type_scope = ModuleScope::new(process, type_scope_address);
            debug!(
                "Loaded scope '{}' with {} classes",
                type_scope.name,
                type_scope.classes.len()
            );
            scopes.insert(type_scope.name.clone(), type_scope);
        }

        Some(Self { scopes })
    }

    pub fn get(&self, library: &str, class: &str, field: &str) -> Option<u64> {
        let scope = self.scopes.get(library)?;
        let class = scope.get_class(class)?;
        class.get(field)
    }

    pub fn get_library(&self, library: &str) -> Option<&ModuleScope> {
        self.scopes.get(library)
    }

    pub fn libraries(&self) -> impl Iterator<Item = &String> {
        self.scopes.keys()
    }
}

pub struct ModuleScope {
    pub name: String,
    pub classes: HashMap<String, Class>,
}

impl ModuleScope {
    fn new(process: &Process, address: u64) -> Self {
        let name = process.read_string(address + 0x08);

        let mut classes = HashMap::new();

        // Hash table with 1024 buckets
        let hash_vector = address + 0x560 + 0x90;
        for i in 0..1024 {
            let mut current_element: u64 = process.read(hash_vector + (i * 24) + 0x28);

            while current_element != 0 {
                let data: u64 = process.read(current_element + 0x10);
                if data != 0 {
                    let class = Class::new(process, data);
                    classes.insert(class.name.clone(), class);
                }
                current_element = process.read(current_element + 0x08);
            }
        }

        // Free list (HashAllocatedBlob)
        let mut current_blob: u64 = process.read(address + 0x560 + 0x20);
        while current_blob != 0 {
            let data: u64 = process.read(current_blob + 0x10);
            if data > process.min && data < process.max {
                let class = Class::new(process, data);
                classes.insert(class.name.clone(), class);
            }
            current_blob = process.read(current_blob);
        }

        Self { name, classes }
    }

    pub fn get(&self, class: &str, field: &str) -> Option<u64> {
        let c = self.classes.get(class)?;
        let f = c.get(field);
        if f.is_none() {
            warn!("Field '{}::{}' not found", class, field);
        }
        f
    }

    pub fn get_class(&self, class: &str) -> Option<&Class> {
        self.classes.get(class)
    }
}

pub struct Class {
    pub name: String,
    pub fields: HashMap<String, u64>,
    pub size: i32,
}

impl Class {
    fn new(process: &Process, address: u64) -> Self {
        let name_ptr: u64 = process.read(address + 0x08);
        let name = process.read_string(name_ptr);

        let mut fields = HashMap::new();
        let field_count: i16 = process.read(address + 0x1C);
        let size: i32 = process.read(address + 0x18);

        if (0..=20000).contains(&field_count) {
            let fields_vec: u64 = process.read(address + 0x28);
            for i in 0..field_count as u64 {
                let field = Field::new(process, fields_vec + (0x20 * i));
                fields.insert(field.name, field.offset);
            }
        }

        Self { name, fields, size }
    }

    pub fn get(&self, field: &str) -> Option<u64> {
        self.fields.get(field).copied()
    }

    pub fn size(&self) -> i32 {
        self.size
    }
}

struct Field {
    name: String,
    offset: u64,
}

impl Field {
    fn new(process: &Process, address: u64) -> Self {
        let name_ptr: u64 = process.read(address);
        let name = process.read_string(name_ptr);
        let offset = process.read::<i32>(address + 0x10) as u64;

        Self { name, offset }
    }
}
