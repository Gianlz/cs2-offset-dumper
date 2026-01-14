use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Offsets {
    pub library: LibraryOffsets,
    pub interface: InterfaceOffsets,
    pub direct: DirectOffsets,
    pub convar: ConvarOffsets,
    pub controller: ControllerOffsets,
    pub pawn: PawnOffsets,
    pub game_scene_node: GameSceneNodeOffsets,
    pub skeleton: SkeletonOffsets,
    pub smoke: SmokeOffsets,
    pub molotov: MolotovOffsets,
    pub inferno: InfernoOffsets,
    pub spotted_state: SpottedStateOffsets,
    pub camera_services: CameraServicesOffsets,
    pub item_services: ItemServicesOffsets,
    pub weapon_services: WeaponServicesOffsets,
    pub observer_services: ObserverServicesOffsets,
    pub weapon: WeaponOffsets,
    pub planted_c4: PlantedC4Offsets,
    pub entity_identity: EntityIdentityOffsets,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct LibraryOffsets {
    pub client: u64,
    pub engine: u64,
    pub tier0: u64,
    pub input: u64,
    pub sdl: u64,
    pub schema: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct InterfaceOffsets {
    pub resource: u64,
    pub entity: u64,
    pub cvar: u64,
    pub input: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DirectOffsets {
    pub local_player: u64,
    pub button_state: u64,
    pub view_matrix: u64,
    pub sdl_window: u64,
    pub planted_c4: u64,
    pub global_vars: u64,
    pub network_game_client: u64,
    pub delta_tick: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ConvarOffsets {
    pub ffa: u64,
    pub sensitivity: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ControllerOffsets {
    pub steam_id: u64,
    pub name: u64,
    pub pawn: u64,
    pub desired_fov: u64,
    pub owner_entity: u64,
    pub color: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PawnOffsets {
    pub health: u64,
    pub armor: u64,
    pub team: u64,
    pub life_state: u64,
    pub weapon: u64,
    pub fov_multiplier: u64,
    pub game_scene_node: u64,
    pub eye_offset: u64,
    pub eye_angles: u64,
    pub velocity: u64,
    pub flags: u64,
    pub aim_punch_cache: u64,
    pub shots_fired: u64,
    pub view_angles: u64,
    pub spotted_state: u64,
    pub crosshair_entity: u64,
    pub is_scoped: u64,
    pub flash_alpha: u64,
    pub flash_duration: u64,
    pub deathmatch_immunity: u64,
    pub camera_services: u64,
    pub item_services: u64,
    pub weapon_services: u64,
    pub observer_services: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct GameSceneNodeOffsets {
    pub dormant: u64,
    pub origin: u64,
    pub model_state: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SkeletonOffsets {
    pub skeleton_instance: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SmokeOffsets {
    pub did_smoke_effect: u64,
    pub smoke_color: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct MolotovOffsets {
    pub is_incendiary: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct InfernoOffsets {
    pub is_burning: u64,
    pub fire_count: u64,
    pub fire_positions: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SpottedStateOffsets {
    pub spotted: u64,
    pub mask: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct CameraServicesOffsets {
    pub fov: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ItemServicesOffsets {
    pub has_defuser: u64,
    pub has_helmet: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct WeaponServicesOffsets {
    pub weapons: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ObserverServicesOffsets {
    pub target: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct WeaponOffsets {
    pub attribute_manager: u64,
    pub item: u64,
    pub item_definition_index: u64,
    pub item_id_high: u64,
    pub fallback_paint_kit: u64,
    pub fallback_seed: u64,
    pub fallback_wear: u64,
    pub fallback_stat_trak: u64,
    pub account_id: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PlantedC4Offsets {
    pub is_ticking: u64,
    pub blow_time: u64,
    pub being_defused: u64,
    pub is_defused: u64,
    pub has_exploded: u64,
    pub defuse_time_left: u64,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct EntityIdentityOffsets {
    pub size: i32,
}
