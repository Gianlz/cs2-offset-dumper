use log::{debug, info, warn};

use crate::offsets::Offsets;
use crate::process::Process;
use crate::schema::Schema;

pub const CLIENT_LIB: &str = "libclient.so";
pub const ENGINE_LIB: &str = "libengine2.so";
pub const TIER0_LIB: &str = "libtier0.so";
pub const INPUT_LIB: &str = "libinputsystem.so";
pub const SDL_LIB: &str = "libSDL3.so.0";
pub const SCHEMA_LIB: &str = "libschemasystem.so";

pub fn find_offsets(process: &Process) -> Option<Offsets> {
    let mut offsets = Offsets::default();

    // Get module base addresses
    offsets.library.client = process.module_base_address(CLIENT_LIB).or_else(|| {
        warn!("Module not found: {}", CLIENT_LIB);
        None
    })?;
    offsets.library.engine = process.module_base_address(ENGINE_LIB).or_else(|| {
        warn!("Module not found: {}", ENGINE_LIB);
        None
    })?;
    offsets.library.tier0 = process.module_base_address(TIER0_LIB).or_else(|| {
        warn!("Module not found: {}", TIER0_LIB);
        None
    })?;
    offsets.library.input = process.module_base_address(INPUT_LIB).or_else(|| {
        warn!("Module not found: {}", INPUT_LIB);
        None
    })?;
    offsets.library.sdl = process.module_base_address(SDL_LIB).or_else(|| {
        warn!("Module not found: {}", SDL_LIB);
        None
    })?;
    offsets.library.schema = process.module_base_address(SCHEMA_LIB).or_else(|| {
        warn!("Module not found: {}", SCHEMA_LIB);
        None
    })?;

    info!("Found all library base addresses");
    debug!("  client: {:#X}", offsets.library.client);
    debug!("  engine: {:#X}", offsets.library.engine);
    debug!("  tier0: {:#X}", offsets.library.tier0);
    debug!("  input: {:#X}", offsets.library.input);
    debug!("  sdl: {:#X}", offsets.library.sdl);
    debug!("  schema: {:#X}", offsets.library.schema);

    // Get interface offsets
    let resource_offset = process
        .get_interface_offset(offsets.library.engine, "GameResourceServiceClientV0")
        .or_else(|| {
            warn!("Could not get GameResourceServiceClient interface");
            None
        })?;
    offsets.interface.resource = resource_offset;
    offsets.interface.entity = process.read::<u64>(offsets.interface.resource + 0x50) + 0x10;

    let cvar_address = process
        .get_interface_offset(offsets.library.tier0, "VEngineCvar0")
        .or_else(|| {
            warn!("Could not get VEngineCvar0 interface");
            None
        })?;
    offsets.interface.cvar = cvar_address;

    let input_address = process
        .get_interface_offset(offsets.library.input, "InputSystemVersion0")
        .or_else(|| {
            warn!("Could not get InputSystemVersion0 interface");
            None
        })?;
    offsets.interface.input = input_address;

    info!("Found all interface offsets");

    // Direct offsets via pattern scanning
    // Local Player
    if let Some(local_player) = process.scan(
        "48 83 3D ? ? ? ? 00 0F 95 C0 C3",
        offsets.library.client,
    ) {
        offsets.direct.local_player = process.get_relative_address(local_player, 0x03, 0x08);
        debug!("local_player: {:#X}", offsets.direct.local_player);
    } else {
        warn!("Could not find local_player pattern");
    }

    // Network Game Client (Engine)
    if let Some(network_client) = process.scan(
        "48 89 3D ? ? ? ? 48 8D 15",
        offsets.library.engine,
    ) {
        offsets.direct.network_game_client = process.get_relative_address(network_client, 0x03, 0x07);
        debug!("network_game_client: {:#X}", offsets.direct.network_game_client);
    } else {
        warn!("Could not find network_game_client pattern");
    }

    offsets.direct.button_state = process.read::<u32>(
        process.get_interface_function(offsets.interface.input, 19) + 0x14,
    ) as u64;

    if let Some(view_matrix) = process.scan(
        "4C 8D 0D ? ? ? ? 4C 89 E6 4C 8D 05",
        offsets.library.client,
    ) {
        offsets.direct.view_matrix =
            process.get_relative_address(view_matrix + 0x0A, 0x03, 0x07);
        debug!("view_matrix: {:#X}", offsets.direct.view_matrix);
    } else {
        warn!("Could not find view_matrix pattern");
    }

    if let Some(sdl_window) = process.get_module_export(offsets.library.sdl, "SDL_GetKeyboardFocus")
    {
        let sdl_window_addr = process.get_relative_address(sdl_window, 0x02, 0x06);
        let sdl_window_ptr = process.read(sdl_window_addr);
        offsets.direct.sdl_window = process.get_relative_address(sdl_window_ptr, 0x03, 0x07);
        debug!("sdl_window: {:#X}", offsets.direct.sdl_window);
    } else {
        warn!("Could not find SDL_GetKeyboardFocus export");
    }

    if let Some(planted_c4) = process.scan(
        "48 8D 35 ? ? ? ? 66 0F EF C0 C6 05 ? ? ? ? 01 48 8D 3D",
        offsets.library.client,
    ) {
        offsets.direct.planted_c4 = process.get_relative_address(planted_c4, 0x03, 0x0E);
        debug!("planted_c4: {:#X}", offsets.direct.planted_c4);
    } else {
        warn!("Could not find planted_c4 pattern");
    }

    if let Some(global_vars) = process.scan(
        "48 8D 05 ? ? ? ? 48 8B 00 8B 50 ? E9",
        offsets.library.client,
    ) {
        offsets.direct.global_vars = process.get_relative_address(global_vars, 0x03, 0x07);
        debug!("global_vars: {:#X}", offsets.direct.global_vars);
    } else {
        warn!("Could not find global_vars pattern");
    }

    info!("Found direct offsets via pattern scanning");

    // Convar offsets
    if let Some(ffa) = process.get_convar(offsets.interface.cvar, "mp_teammates_are_enemies") {
        offsets.convar.ffa = ffa;
    }
    if let Some(sensitivity) = process.get_convar(offsets.interface.cvar, "sensitivity") {
        offsets.convar.sensitivity = sensitivity;
    }

    // Schema-based offsets
    info!("Loading schema system...");
    let schema = Schema::new(process, offsets.library.schema).or_else(|| {
        warn!("Failed to initialize schema system");
        None
    })?;

    let client = schema.get_library(CLIENT_LIB).or_else(|| {
        warn!("Failed to get client library from schema");
        None
    })?;
    info!(
        "Loaded {} classes from {}",
        client.classes.len(),
        CLIENT_LIB
    );

    // Controller offsets
    offsets.controller.steam_id = client.get("CBasePlayerController", "m_steamID")?;
    offsets.controller.name = client.get("CBasePlayerController", "m_iszPlayerName")?;
    offsets.controller.pawn = client.get("CBasePlayerController", "m_hPawn")?;
    offsets.controller.desired_fov = client.get("CBasePlayerController", "m_iDesiredFOV")?;
    offsets.controller.owner_entity = client.get("C_BaseEntity", "m_hOwnerEntity")?;
    offsets.controller.color = client.get("CCSPlayerController", "m_iCompTeammateColor")?;

    // Pawn offsets
    offsets.pawn.health = client.get("C_BaseEntity", "m_iHealth")?;
    offsets.pawn.armor = client.get("C_CSPlayerPawn", "m_ArmorValue")?;
    offsets.pawn.team = client.get("C_BaseEntity", "m_iTeamNum")?;
    offsets.pawn.life_state = client.get("C_BaseEntity", "m_lifeState")?;
    offsets.pawn.weapon = client.get("C_CSPlayerPawn", "m_pClippingWeapon")?;
    offsets.pawn.fov_multiplier = client.get("C_BasePlayerPawn", "m_flFOVSensitivityAdjust")?;
    offsets.pawn.game_scene_node = client.get("C_BaseEntity", "m_pGameSceneNode")?;
    offsets.pawn.eye_offset = client.get("C_BaseModelEntity", "m_vecViewOffset")?;
    offsets.pawn.eye_angles = client.get("C_CSPlayerPawn", "m_angEyeAngles")?;
    offsets.pawn.velocity = client.get("C_BaseEntity", "m_vecAbsVelocity")?;
    offsets.pawn.flags = client.get("C_BaseEntity", "m_fFlags")?;
    offsets.pawn.aim_punch_cache = client.get("C_CSPlayerPawn", "m_aimPunchCache")?;
    offsets.pawn.shots_fired = client.get("C_CSPlayerPawn", "m_iShotsFired")?;
    offsets.pawn.view_angles = client.get("C_BasePlayerPawn", "v_angle")?;
    offsets.pawn.spotted_state = client.get("C_CSPlayerPawn", "m_entitySpottedState")?;
    offsets.pawn.crosshair_entity = client.get("C_CSPlayerPawn", "m_iIDEntIndex")?;
    offsets.pawn.is_scoped = client.get("C_CSPlayerPawn", "m_bIsScoped")?;
    offsets.pawn.flash_alpha = client.get("C_CSPlayerPawnBase", "m_flFlashMaxAlpha")?;
    offsets.pawn.flash_duration = client.get("C_CSPlayerPawnBase", "m_flFlashDuration")?;
    offsets.pawn.deathmatch_immunity = client.get("C_CSPlayerPawn", "m_bGunGameImmunity")?;
    offsets.pawn.camera_services = client.get("C_BasePlayerPawn", "m_pCameraServices")?;
    offsets.pawn.item_services = client.get("C_BasePlayerPawn", "m_pItemServices")?;
    offsets.pawn.weapon_services = client.get("C_BasePlayerPawn", "m_pWeaponServices")?;
    offsets.pawn.observer_services = client.get("C_BasePlayerPawn", "m_pObserverServices")?;

    // Game scene node offsets
    offsets.game_scene_node.dormant = client.get("CGameSceneNode", "m_bDormant")?;
    offsets.game_scene_node.origin = client.get("CGameSceneNode", "m_vecAbsOrigin")?;
    offsets.game_scene_node.model_state = client.get("CSkeletonInstance", "m_modelState")?;

    // Skeleton offsets
    offsets.skeleton.skeleton_instance =
        client.get("CBodyComponentSkeletonInstance", "m_skeletonInstance")?;

    // Smoke offsets
    offsets.smoke.did_smoke_effect = client.get("C_SmokeGrenadeProjectile", "m_bDidSmokeEffect")?;
    offsets.smoke.smoke_color = client.get("C_SmokeGrenadeProjectile", "m_vSmokeColor")?;

    // Molotov offsets
    offsets.molotov.is_incendiary = client.get("C_MolotovProjectile", "m_bIsIncGrenade")?;

    // Inferno offsets
    offsets.inferno.is_burning = client.get("C_Inferno", "m_bFireIsBurning")?;
    offsets.inferno.fire_count = client.get("C_Inferno", "m_fireCount")?;
    offsets.inferno.fire_positions = client.get("C_Inferno", "m_firePositions")?;

    // Spotted state offsets
    offsets.spotted_state.spotted = client.get("EntitySpottedState_t", "m_bSpotted")?;
    offsets.spotted_state.mask = client.get("EntitySpottedState_t", "m_bSpottedByMask")?;

    // Camera services offsets
    offsets.camera_services.fov = client.get("CCSPlayerBase_CameraServices", "m_iFOV")?;

    // Item services offsets
    offsets.item_services.has_defuser = client.get("CCSPlayer_ItemServices", "m_bHasDefuser")?;
    offsets.item_services.has_helmet = client.get("CCSPlayer_ItemServices", "m_bHasHelmet")?;

    // Weapon services offsets
    offsets.weapon_services.weapons = client.get("CPlayer_WeaponServices", "m_hMyWeapons")?;

    // Observer services offsets
    offsets.observer_services.target =
        client.get("CPlayer_ObserverServices", "m_hObserverTarget")?;

    offsets.weapon.attribute_manager = client.get("C_EconEntity", "m_AttributeManager")?;
    offsets.weapon.item = client.get("C_AttributeContainer", "m_Item")?;
    offsets.weapon.item_definition_index = client.get("C_EconItemView", "m_iItemDefinitionIndex")?;
    offsets.weapon.item_id_high = client.get("C_EconItemView", "m_iItemIDHigh")?; // Added
    offsets.weapon.fallback_paint_kit = client.get("C_EconEntity", "m_nFallbackPaintKit")?;
    offsets.weapon.fallback_seed = client.get("C_EconEntity", "m_nFallbackSeed")?;
    offsets.weapon.fallback_wear = client.get("C_EconEntity", "m_flFallbackWear")?;
    offsets.weapon.fallback_stat_trak = client.get("C_EconEntity", "m_nFallbackStatTrak")?;
    offsets.weapon.account_id = client.get("C_EconItemView", "m_iAccountID")?;

    // Try to find m_nDeltaTick in engine (unlikely via schema for client lib, check engine lib)
    if let Some(engine_lib) = schema.get_library(ENGINE_LIB) {
        // Checking CNetworkGameClient if it exists in schema
        if let Some(tick) = engine_lib.get("CNetworkGameClient", "m_nDeltaTick") {
            offsets.direct.delta_tick = tick;
            info!("Found m_nDeltaTick from schema: {:#X}", tick);
        } else {
             // Fallback
             offsets.direct.delta_tick = 0x178; 
        }
    } else {
        offsets.direct.delta_tick = 0x178;
    }

    // Planted C4 offsets
    offsets.planted_c4.is_ticking = client.get("C_PlantedC4", "m_bBombTicking")?;
    offsets.planted_c4.blow_time = client.get("C_PlantedC4", "m_flC4Blow")?;
    offsets.planted_c4.being_defused = client.get("C_PlantedC4", "m_bBeingDefused")?;
    offsets.planted_c4.is_defused = client.get("C_PlantedC4", "m_bBombDefused")?;
    offsets.planted_c4.has_exploded = client.get("C_PlantedC4", "m_bHasExploded")?;
    offsets.planted_c4.defuse_time_left = client.get("C_PlantedC4", "m_flDefuseCountDown")?;

    // Entity identity size
    offsets.entity_identity.size = client.get_class("CEntityIdentity")?.size();

    info!("Successfully loaded all schema-based offsets");

    Some(offsets)
}
