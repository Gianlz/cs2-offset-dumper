mod process;
mod offsets;

use crate::process::Process;
use anyhow::{Result, Context};
use simplelog::{Config, LevelFilter, TermLogger, TerminalMode, ColorChoice};
use log::{error, info, warn, debug};

fn main() -> Result<()> {
    TermLogger::init(
        LevelFilter::Info,
        Config::default(),
        TerminalMode::Mixed,
        ColorChoice::Auto,
    ).unwrap();

    info!("Starting CS2 External Skin Changer...");

    // Safe attach attempts
    match Process::new("cs2") {
        Ok(proc) => {
            info!("Successfully attached to CS2 (PID: {})", proc.pid);

            unsafe {
                 // 1. Get Access to Modules
                 let client_base = proc.module_base_address("libclient.so").context("Failed to find libclient.so")?;
                 let engine_base = proc.module_base_address("libengine2.so").context("Failed to find libengine2.so")?;
                 
                 info!("Client Base: {:#X}", client_base);
                 info!("Engine Base: {:#X}", engine_base);

                 // 2. Resolve Local Player address using relative offset logic
                 let relative_local_player = offsets::direct::LOCAL_PLAYER.wrapping_sub(offsets::library::CLIENT);
                 let local_player_ptr_addr = client_base + relative_local_player;
                 
                 info!("LocalPlayer Pointer Address: {:#X}", local_player_ptr_addr);
                 
                 // Main Loop
                 loop {
                     // 3. Read LocalPlayer Controller
                     let local_player_controller = proc.read::<u64>(local_player_ptr_addr).unwrap_or(0);
                     if local_player_controller == 0 {
                         std::thread::sleep(std::time::Duration::from_millis(1000));
                         continue;
                     }

                     // 4. Get Pawn Handle
                     let pawn_handle = proc.read::<u32>(local_player_controller + offsets::controller::PAWN).unwrap_or(0);
                     if pawn_handle == 0 || pawn_handle == 0xFFFFFFFF {
                         std::thread::sleep(std::time::Duration::from_millis(1000));
                         continue;
                     }
                     
                     // 5. Get Entity List Address (Dynamic)
                     // Using uppercase RESOURCE constant from offsets.rs
                     let relative_resource = offsets::interface::RESOURCE.wrapping_sub(offsets::library::ENGINE);
                     let current_resource = engine_base + relative_resource;
                     let current_entity_list = proc.read::<u64>(current_resource + 0x50).unwrap_or(0).wrapping_add(0x10);

                     // 6. Get Pawn Address
                     let pawn_addr = get_entity_by_handle(&proc, current_entity_list, pawn_handle);
                     
                     if pawn_addr == 0 {
                         continue;
                     }

                     // 7. Get Weapon Services
                     let weapon_services = proc.read::<u64>(pawn_addr + offsets::pawn::WEAPON_SERVICES).unwrap_or(0);
                     if weapon_services == 0 {
                         continue;
                     }

                     // 8. Iterate Weapons
                     let my_weapons_base = weapon_services + offsets::weapon_services::WEAPONS;
                     
                     let weapons_count = proc.read::<u32>(my_weapons_base).unwrap_or(0);
                     let weapons_data = proc.read::<u64>(my_weapons_base + 0x08).unwrap_or(0);
                     
                     if weapons_count > 0 && weapons_count < 64 && weapons_data != 0 {
                         for i in 0..weapons_count {
                             // Read Handle
                             let weapon_handle = proc.read::<u32>(weapons_data + (i as u64 * 4)).unwrap_or(0);
                             let weapon_addr = get_entity_by_handle(&proc, current_entity_list, weapon_handle);
                             
                             if weapon_addr != 0 {
                                 // Read Item Def Index
                                 let item_def = proc.read::<u16>(weapon_addr + offsets::weapon::ATTRIBUTE_MANAGER + offsets::weapon::ITEM + offsets::weapon::ITEM_DEFINITION_INDEX).unwrap_or(0);
                                 let item_id_high = proc.read::<u32>(weapon_addr + offsets::weapon::ATTRIBUTE_MANAGER + offsets::weapon::ITEM + offsets::weapon::ITEM_ID_HIGH).unwrap_or(0);
                                 
                                 // info!("Weapon [{}]: Handle={:#X} DefIndex={}", i, weapon_handle, item_def);
                             }
                         }
                     }
                     
                     std::thread::sleep(std::time::Duration::from_millis(1000));
                 }
            }
        },
        Err(e) => {
            error!("Failed to attached: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}

unsafe fn get_entity_by_handle(proc: &Process, entity_list: u64, handle: u32) -> u64 {
    let index = (handle & 0x7FFF) as u64;
    let page_id = index >> 9;
    let slot_id = index & 0x1FF;
    
    let list_entry = proc.read::<u64>(entity_list + (page_id * 8)).unwrap_or(0);
    if list_entry == 0 {
        return 0;
    }
    
    let entity_identity = list_entry + (slot_id * 120); 
    let player_pawn_ptr = proc.read::<u64>(entity_identity).unwrap_or(0);
    
    player_pawn_ptr
}
