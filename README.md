# CS2 Offset Dumper (Linux) - Schema-based

Update-proof offset dumper for Counter-Strike 2 on Linux. Reads offsets directly from the game's schema system at runtime.

## How It Works

Unlike pattern-based dumpers that break on game updates, this tool:
1. Reads interface pointers from the game's export table
2. Parses the schema system (`libschemasystem.so`) to get class/field metadata
3. Extracts field offsets directly from the game's own type information

This means offsets stay valid across most game updates.

## Requirements

- Rust (LTS)
- CS2 running on Linux
- Root privileges (for `/proc/pid/mem` access)

## Build

```bash
cargo build --release
```

## Usage

```bash
# CS2 must be running
sudo ./target/release/cs2_offset_dumper

# Verbose output
sudo ./target/release/cs2_offset_dumper -v

# Debug output
sudo ./target/release/cs2_offset_dumper -vv
```

## Output

Results are saved to `output/` in multiple formats:
- `offsets.json` - Full structured JSON
- `offsets.rs` - Rust constants
- `offsets.hpp` - C++ header

## Skin Changer Implementation Notes

Technically possible with these offsets. The dumper already has the key offsets needed:

- `weapon.attribute_manager` (4952) - `C_EconEntity`'s attribute container
- `weapon.item` (80) - The `CEconItemView` within the container
- `weapon.item_definition_index` (4290) - The weapon/skin ID

A skin changer would need to:

1. Find the player's weapon via `pawn.weapon` or `weapon_services.weapons`
2. Navigate to the `AttributeManager` → `Item` → modify fields like `m_iItemDefinitionIndex`, `m_nFallbackPaintKit`, `m_nFallbackSeed`, `m_flFallbackWear`

### Important Caveats

- **Write capability needed**: The current dumper is read-only. You'd need to add `process_vm_writev` or write to `/proc/pid/mem`
- **Missing offsets**: You'd need additional schema fields:
  - `m_nFallbackPaintKit` (paint kit ID)
  - `m_nFallbackSeed` (pattern seed)
  - `m_flFallbackWear` (float wear value)
  - `m_nFallbackStatTrak` (stattrak counter)
  - `m_iAccountID` (for ownership)

## Credits

Schema parsing approach based on [deadlocked](https://github.com/avitran0/deadlocked).
