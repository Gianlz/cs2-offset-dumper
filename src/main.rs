use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use clap::Parser;
use log::{info, LevelFilter};
use simplelog::{ColorChoice, Config, TermLogger, TerminalMode};

mod finder;
mod offsets;
mod process;
mod schema;

use process::Process;

#[derive(Debug, Parser)]
#[command(author, version, about = "CS2 Offset Dumper for Linux (Schema-based)")]
struct Args {
    /// Output directory for dumped offsets
    #[arg(short, long, default_value = "output")]
    output: PathBuf,

    /// Process name
    #[arg(short, long, default_value = "cs2")]
    process: String,

    /// Verbosity level (can be repeated)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let level = match args.verbose {
        0 => LevelFilter::Info,
        1 => LevelFilter::Debug,
        _ => LevelFilter::Trace,
    };

    TermLogger::init(
        level,
        Config::default(),
        TerminalMode::Mixed,
        ColorChoice::Auto,
    )?;

    info!("CS2 Offset Dumper - Linux (Schema-based)");
    info!("Attaching to process: {}", args.process);

    let now = Instant::now();

    let process = Process::new(&args.process)?;
    info!("Attached to PID: {}", process.pid);

    let offsets = finder::find_offsets(&process).ok_or_else(|| {
        anyhow::anyhow!("Failed to find offsets - make sure CS2 is running and you have root access")
    })?;

    // Save outputs
    fs::create_dir_all(&args.output)?;

    // JSON output
    let json_path = args.output.join("offsets.json");
    let json = serde_json::to_string_pretty(&offsets)?;
    fs::write(&json_path, &json)?;
    info!("Saved: {:?}", json_path);

    // Rust output
    let rust_path = args.output.join("offsets.rs");
    let rust_content = generate_rust_output(&offsets);
    fs::write(&rust_path, rust_content)?;
    info!("Saved: {:?}", rust_path);

    // C++ header output
    let hpp_path = args.output.join("offsets.hpp");
    let hpp_content = generate_hpp_output(&offsets);
    fs::write(&hpp_path, hpp_content)?;
    info!("Saved: {:?}", hpp_path);

    info!("Completed in {:.2?}", now.elapsed());

    Ok(())
}

fn generate_rust_output(offsets: &offsets::Offsets) -> String {
    let mut out = String::new();
    out.push_str("// Auto-generated CS2 offsets for Linux (Schema-based)\n");
    out.push_str("// These offsets are read from the game's schema system\n\n");

    out.push_str("pub mod library {\n");
    out.push_str(&format!("    pub const CLIENT: u64 = {:#X};\n", offsets.library.client));
    out.push_str(&format!("    pub const ENGINE: u64 = {:#X};\n", offsets.library.engine));
    out.push_str(&format!("    pub const TIER0: u64 = {:#X};\n", offsets.library.tier0));
    out.push_str(&format!("    pub const INPUT: u64 = {:#X};\n", offsets.library.input));
    out.push_str(&format!("    pub const SDL: u64 = {:#X};\n", offsets.library.sdl));
    out.push_str(&format!("    pub const SCHEMA: u64 = {:#X};\n", offsets.library.schema));
    out.push_str("}\n\n");

    out.push_str("pub mod direct {\n");
    out.push_str(&format!("    pub const LOCAL_PLAYER: u64 = {:#X};\n", offsets.direct.local_player));
    out.push_str(&format!("    pub const BUTTON_STATE: u64 = {:#X};\n", offsets.direct.button_state));
    out.push_str(&format!("    pub const VIEW_MATRIX: u64 = {:#X};\n", offsets.direct.view_matrix));
    out.push_str(&format!("    pub const SDL_WINDOW: u64 = {:#X};\n", offsets.direct.sdl_window));
    out.push_str(&format!("    pub const PLANTED_C4: u64 = {:#X};\n", offsets.direct.planted_c4));
    out.push_str(&format!("    pub const GLOBAL_VARS: u64 = {:#X};\n", offsets.direct.global_vars));
    out.push_str(&format!("    pub const NETWORK_GAME_CLIENT: u64 = {:#X};\n", offsets.direct.network_game_client));
    out.push_str(&format!("    pub const DELTA_TICK: u64 = {:#X};\n", offsets.direct.delta_tick));
    out.push_str("}\n\n");

    out.push_str("pub mod controller {\n");
    out.push_str(&format!("    pub const STEAM_ID: u64 = {:#X};\n", offsets.controller.steam_id));
    out.push_str(&format!("    pub const NAME: u64 = {:#X};\n", offsets.controller.name));
    out.push_str(&format!("    pub const PAWN: u64 = {:#X};\n", offsets.controller.pawn));
    out.push_str(&format!("    pub const DESIRED_FOV: u64 = {:#X};\n", offsets.controller.desired_fov));
    out.push_str(&format!("    pub const OWNER_ENTITY: u64 = {:#X};\n", offsets.controller.owner_entity));
    out.push_str(&format!("    pub const COLOR: u64 = {:#X};\n", offsets.controller.color));
    out.push_str("}\n\n");

    out.push_str("pub mod pawn {\n");
    out.push_str(&format!("    pub const HEALTH: u64 = {:#X};\n", offsets.pawn.health));
    out.push_str(&format!("    pub const ARMOR: u64 = {:#X};\n", offsets.pawn.armor));
    out.push_str(&format!("    pub const TEAM: u64 = {:#X};\n", offsets.pawn.team));
    out.push_str(&format!("    pub const LIFE_STATE: u64 = {:#X};\n", offsets.pawn.life_state));
    out.push_str(&format!("    pub const WEAPON: u64 = {:#X};\n", offsets.pawn.weapon));
    out.push_str(&format!("    pub const FOV_MULTIPLIER: u64 = {:#X};\n", offsets.pawn.fov_multiplier));
    out.push_str(&format!("    pub const GAME_SCENE_NODE: u64 = {:#X};\n", offsets.pawn.game_scene_node));
    out.push_str(&format!("    pub const EYE_OFFSET: u64 = {:#X};\n", offsets.pawn.eye_offset));
    out.push_str(&format!("    pub const EYE_ANGLES: u64 = {:#X};\n", offsets.pawn.eye_angles));
    out.push_str(&format!("    pub const VELOCITY: u64 = {:#X};\n", offsets.pawn.velocity));
    out.push_str(&format!("    pub const FLAGS: u64 = {:#X};\n", offsets.pawn.flags));
    out.push_str(&format!("    pub const AIM_PUNCH_CACHE: u64 = {:#X};\n", offsets.pawn.aim_punch_cache));
    out.push_str(&format!("    pub const SHOTS_FIRED: u64 = {:#X};\n", offsets.pawn.shots_fired));
    out.push_str(&format!("    pub const VIEW_ANGLES: u64 = {:#X};\n", offsets.pawn.view_angles));
    out.push_str(&format!("    pub const SPOTTED_STATE: u64 = {:#X};\n", offsets.pawn.spotted_state));
    out.push_str(&format!("    pub const CROSSHAIR_ENTITY: u64 = {:#X};\n", offsets.pawn.crosshair_entity));
    out.push_str(&format!("    pub const IS_SCOPED: u64 = {:#X};\n", offsets.pawn.is_scoped));
    out.push_str(&format!("    pub const FLASH_ALPHA: u64 = {:#X};\n", offsets.pawn.flash_alpha));
    out.push_str(&format!("    pub const FLASH_DURATION: u64 = {:#X};\n", offsets.pawn.flash_duration));
    out.push_str(&format!("    pub const DEATHMATCH_IMMUNITY: u64 = {:#X};\n", offsets.pawn.deathmatch_immunity));
    out.push_str(&format!("    pub const CAMERA_SERVICES: u64 = {:#X};\n", offsets.pawn.camera_services));
    out.push_str(&format!("    pub const ITEM_SERVICES: u64 = {:#X};\n", offsets.pawn.item_services));
    out.push_str(&format!("    pub const WEAPON_SERVICES: u64 = {:#X};\n", offsets.pawn.weapon_services));
    out.push_str(&format!("    pub const OBSERVER_SERVICES: u64 = {:#X};\n", offsets.pawn.observer_services));
    out.push_str("}\n\n");
    
    out.push_str("pub mod weapon_services {\n");
    out.push_str(&format!("    pub const WEAPONS: u64 = {:#X};\n", offsets.weapon_services.weapons));
    out.push_str("}\n\n");

    out.push_str("pub mod game_scene_node {\n");
    out.push_str(&format!("    pub const DORMANT: u64 = {:#X};\n", offsets.game_scene_node.dormant));
    out.push_str(&format!("    pub const ORIGIN: u64 = {:#X};\n", offsets.game_scene_node.origin));
    out.push_str(&format!("    pub const MODEL_STATE: u64 = {:#X};\n", offsets.game_scene_node.model_state));
    out.push_str("}\n\n");

    out.push_str("pub mod weapon {\n");
    out.push_str(&format!("    pub const ATTRIBUTE_MANAGER: u64 = {:#X};\n", offsets.weapon.attribute_manager));
    out.push_str(&format!("    pub const ITEM: u64 = {:#X};\n", offsets.weapon.item));
    out.push_str(&format!("    pub const ITEM_DEFINITION_INDEX: u64 = {:#X};\n", offsets.weapon.item_definition_index));
    out.push_str(&format!("    pub const ITEM_ID_HIGH: u64 = {:#X};\n", offsets.weapon.item_id_high));
    out.push_str(&format!("    pub const FALLBACK_PAINT_KIT: u64 = {:#X};\n", offsets.weapon.fallback_paint_kit));
    out.push_str(&format!("    pub const FALLBACK_SEED: u64 = {:#X};\n", offsets.weapon.fallback_seed));
    out.push_str(&format!("    pub const FALLBACK_WEAR: u64 = {:#X};\n", offsets.weapon.fallback_wear));
    out.push_str(&format!("    pub const FALLBACK_STAT_TRAK: u64 = {:#X};\n", offsets.weapon.fallback_stat_trak));
    out.push_str(&format!("    pub const ACCOUNT_ID: u64 = {:#X};\n", offsets.weapon.account_id));
    out.push_str("}\n\n");

    out.push_str("pub mod planted_c4 {\n");
    out.push_str(&format!("    pub const IS_TICKING: u64 = {:#X};\n", offsets.planted_c4.is_ticking));
    out.push_str(&format!("    pub const BLOW_TIME: u64 = {:#X};\n", offsets.planted_c4.blow_time));
    out.push_str(&format!("    pub const BEING_DEFUSED: u64 = {:#X};\n", offsets.planted_c4.being_defused));
    out.push_str(&format!("    pub const IS_DEFUSED: u64 = {:#X};\n", offsets.planted_c4.is_defused));
    out.push_str(&format!("    pub const HAS_EXPLODED: u64 = {:#X};\n", offsets.planted_c4.has_exploded));
    out.push_str(&format!("    pub const DEFUSE_TIME_LEFT: u64 = {:#X};\n", offsets.planted_c4.defuse_time_left));
    out.push_str("}\n\n");

    out.push_str("pub mod entity_identity {\n");
    out.push_str(&format!("    pub const SIZE: i32 = {};\n", offsets.entity_identity.size));
    out.push_str("}\n");

    out
}

fn generate_hpp_output(offsets: &offsets::Offsets) -> String {
    let mut out = String::new();
    out.push_str("// Auto-generated CS2 offsets for Linux (Schema-based)\n");
    out.push_str("#pragma once\n");
    out.push_str("#include <cstdint>\n\n");

    out.push_str("namespace cs2 {\n\n");

    out.push_str("namespace direct {\n");
    out.push_str(&format!("    constexpr std::uintptr_t local_player = {:#X};\n", offsets.direct.local_player));
    out.push_str(&format!("    constexpr std::uintptr_t button_state = {:#X};\n", offsets.direct.button_state));
    out.push_str(&format!("    constexpr std::uintptr_t view_matrix = {:#X};\n", offsets.direct.view_matrix));
    out.push_str(&format!("    constexpr std::uintptr_t global_vars = {:#X};\n", offsets.direct.global_vars));
    out.push_str(&format!("    constexpr std::uintptr_t network_game_client = {:#X};\n", offsets.direct.network_game_client));
    out.push_str(&format!("    constexpr std::uintptr_t delta_tick = {:#X};\n", offsets.direct.delta_tick));
    out.push_str("}\n\n");

    out.push_str("namespace controller {\n");
    out.push_str(&format!("    constexpr std::uintptr_t steam_id = {:#X};\n", offsets.controller.steam_id));
    out.push_str(&format!("    constexpr std::uintptr_t name = {:#X};\n", offsets.controller.name));
    out.push_str(&format!("    constexpr std::uintptr_t pawn = {:#X};\n", offsets.controller.pawn));
    out.push_str("}\n\n");

    out.push_str("namespace pawn {\n");
    out.push_str(&format!("    constexpr std::uintptr_t health = {:#X};\n", offsets.pawn.health));
    out.push_str(&format!("    constexpr std::uintptr_t armor = {:#X};\n", offsets.pawn.armor));
    out.push_str(&format!("    constexpr std::uintptr_t team = {:#X};\n", offsets.pawn.team));
    out.push_str(&format!("    constexpr std::uintptr_t life_state = {:#X};\n", offsets.pawn.life_state));
    out.push_str(&format!("    constexpr std::uintptr_t game_scene_node = {:#X};\n", offsets.pawn.game_scene_node));
    out.push_str(&format!("    constexpr std::uintptr_t eye_angles = {:#X};\n", offsets.pawn.eye_angles));
    out.push_str(&format!("    constexpr std::uintptr_t is_scoped = {:#X};\n", offsets.pawn.is_scoped));
    out.push_str("}\n\n");
    
    out.push_str("namespace weapon_services {\n");
    out.push_str(&format!("    constexpr std::uintptr_t weapons = {:#X};\n", offsets.weapon_services.weapons));
    out.push_str("}\n\n");

    out.push_str("namespace game_scene_node {\n");
    out.push_str(&format!("    constexpr std::uintptr_t dormant = {:#X};\n", offsets.game_scene_node.dormant));
    out.push_str(&format!("    constexpr std::uintptr_t origin = {:#X};\n", offsets.game_scene_node.origin));
    out.push_str("}\n\n");

    out.push_str("namespace weapon {\n");
    out.push_str(&format!("    constexpr std::uintptr_t attribute_manager = {:#X};\n", offsets.weapon.attribute_manager));
    out.push_str(&format!("    constexpr std::uintptr_t item = {:#X};\n", offsets.weapon.item));
    out.push_str(&format!("    constexpr std::uintptr_t item_definition_index = {:#X};\n", offsets.weapon.item_definition_index));
    out.push_str(&format!("    constexpr std::uintptr_t item_id_high = {:#X};\n", offsets.weapon.item_id_high));
    out.push_str(&format!("    constexpr std::uintptr_t fallback_paint_kit = {:#X};\n", offsets.weapon.fallback_paint_kit));
    out.push_str(&format!("    constexpr std::uintptr_t fallback_seed = {:#X};\n", offsets.weapon.fallback_seed));
    out.push_str(&format!("    constexpr std::uintptr_t fallback_wear = {:#X};\n", offsets.weapon.fallback_wear));
    out.push_str(&format!("    constexpr std::uintptr_t fallback_stat_trak = {:#X};\n", offsets.weapon.fallback_stat_trak));
    out.push_str(&format!("    constexpr std::uintptr_t account_id = {:#X};\n", offsets.weapon.account_id));
    out.push_str("}\n\n");

    out.push_str("} // namespace cs2\n");

    out
}
