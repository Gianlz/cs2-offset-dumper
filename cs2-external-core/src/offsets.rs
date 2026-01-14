// Auto-generated CS2 offsets for Linux (Schema-based)
// These offsets are read from the game's schema system

pub mod library {
    pub const CLIENT: u64 = 0x7F3B31800000;
    pub const ENGINE: u64 = 0x7F3CB1E00000;
    pub const TIER0: u64 = 0x7F3CB3C00000;
    pub const INPUT: u64 = 0x7F3CAC17E000;
    pub const SDL: u64 = 0x7F3CADC00000;
    pub const SCHEMA: u64 = 0x7F3CA5E79000;
}

pub mod interface {
    pub const RESOURCE: u64 = 0x7F3CB1EE99A0;
    pub const ENTITY: u64 = 0x7F3B323F5010;
}

pub mod direct {
    pub const LOCAL_PLAYER: u64 = 0x7F3B358B7838;
    pub const BUTTON_STATE: u64 = 0x12B8;
    pub const VIEW_MATRIX: u64 = 0x7F3B358DB2C0;
    pub const SDL_WINDOW: u64 = 0x7F3CADECB7A0;
    pub const PLANTED_C4: u64 = 0x7F3B35723147;
    pub const GLOBAL_VARS: u64 = 0x7F3B356D4358;
    pub const NETWORK_GAME_CLIENT: u64 = 0x0;
    pub const DELTA_TICK: u64 = 0x178;
}

pub mod controller {
    pub const STEAM_ID: u64 = 0x900;
    pub const NAME: u64 = 0x878;
    pub const PAWN: u64 = 0x844;
    pub const DESIRED_FOV: u64 = 0x90C;
    pub const OWNER_ENTITY: u64 = 0x6A0;
    pub const COLOR: u64 = 0x9C8;
}

pub mod pawn {
    pub const HEALTH: u64 = 0x4C4;
    pub const ARMOR: u64 = 0x363C;
    pub const TEAM: u64 = 0x563;
    pub const LIFE_STATE: u64 = 0x4CC;
    pub const WEAPON: u64 = 0x4CD0;
    pub const FOV_MULTIPLIER: u64 = 0x1560;
    pub const GAME_SCENE_NODE: u64 = 0x4A8;
    pub const EYE_OFFSET: u64 = 0xD10;
    pub const EYE_ANGLES: u64 = 0x4CE0;
    pub const VELOCITY: u64 = 0x574;
    pub const FLAGS: u64 = 0x570;
    pub const AIM_PUNCH_CACHE: u64 = 0x16D0;
    pub const SHOTS_FIRED: u64 = 0x361C;
    pub const VIEW_ANGLES: u64 = 0x1470;
    pub const SPOTTED_STATE: u64 = 0x35F0;
    pub const CROSSHAIR_ENTITY: u64 = 0x4DC4;
    pub const IS_SCOPED: u64 = 0x3608;
    pub const FLASH_ALPHA: u64 = 0x15D4;
    pub const FLASH_DURATION: u64 = 0x15D8;
    pub const DEATHMATCH_IMMUNITY: u64 = 0x4C84;
    pub const CAMERA_SERVICES: u64 = 0x13F0;
    pub const ITEM_SERVICES: u64 = 0x13C0;
    pub const WEAPON_SERVICES: u64 = 0x13B8;
    pub const OBSERVER_SERVICES: u64 = 0x13D0;
}

pub mod weapon_services {
    pub const WEAPONS: u64 = 0x40;
}

pub mod game_scene_node {
    pub const DORMANT: u64 = 0x10B;
    pub const ORIGIN: u64 = 0xD0;
    pub const MODEL_STATE: u64 = 0x190;
}

pub mod weapon {
    pub const ATTRIBUTE_MANAGER: u64 = 0x1358;
    pub const ITEM: u64 = 0x50;
    pub const ITEM_DEFINITION_INDEX: u64 = 0x10C2;
    pub const ITEM_ID_HIGH: u64 = 0x10D8;
    pub const FALLBACK_PAINT_KIT: u64 = 0x2740;
    pub const FALLBACK_SEED: u64 = 0x2744;
    pub const FALLBACK_WEAR: u64 = 0x2748;
    pub const FALLBACK_STAT_TRAK: u64 = 0x274C;
    pub const ACCOUNT_ID: u64 = 0x10E0;
}

pub mod planted_c4 {
    pub const IS_TICKING: u64 = 0x1120;
    pub const BLOW_TIME: u64 = 0x1150;
    pub const BEING_DEFUSED: u64 = 0x115C;
    pub const IS_DEFUSED: u64 = 0x1174;
    pub const HAS_EXPLODED: u64 = 0x1155;
    pub const DEFUSE_TIME_LEFT: u64 = 0x1170;
}

pub mod entity_identity {
    pub const SIZE: i32 = 112;
}
