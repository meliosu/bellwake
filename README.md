# Bellwake

On Pip's first shift as a rabbit courier, the sun has gone missing. Carry a letter from the sea to Dawn across seven islands. Scenery and characters use Unicode Braille dots. Dialogue, menus and the HUD use your terminal font by default. Press **T** at any time for all-Braille lettering.

## Play

Run this from the project directory with a recent stable Rust toolchain.

```sh
cargo run --release
```

Use a UTF-8 terminal with true color, a font that includes Braille patterns, and at least **80 columns × 24 rows**. If the dots appear as empty squares, try a font such as CaskaydiaMono Nerd Font Mono. A wider window shows more of the course ahead. The game freezes when the window is too small.

| Key | Action |
| --- | --- |
| Enter | Start the campaign, advance dialogue, resume, or return to the title after the ending |
| 1 through 7 on the title screen | Practice one island without playing through the campaign |
| T | Switch between the terminal font and Braille lettering |
| A / D or ← / → | Run left or right |
| Space, W or ↑ | Jump, then press again in the air to spread Pip's ears |
| S or ↓ | Brake |
| X | Sing a pulse that clears nearby foes and incoming shots |
| C | Dash in the direction Pip faces, even in the air |
| Z in midair | Open the scarf to glide, then tap again to drop |
| V | Shield against spikes, enemies and shots for 1.4 seconds |
| H, P or Esc | Pause and show controls |
| Enter or Esc during a crossing | Skip the crossing and land immediately |
| Esc during dialogue | Skip the conversation |
| R while paused | Restart this island |
| M while paused | End this run and return to the title screen |
| Q or Ctrl+C | Quit |

Terminals that report key releases give the most precise control. In a terminal that only sends presses, tap or hold a direction to run. Pip keeps moving in that direction during a jump. Tap S to stop in midair or the opposite direction to turn.

## Between islands

Each crossing lasts about seven seconds. Pip and Moss travel by paper plane, sailboat, hot-air balloon, dandelion seed, steam train and cable car. Each ride reveals the next island in a different way. The last bell brings the letter to Dawn.

The run timer pauses during these scenes. Press **Enter** or **Esc** to skip straight to the first line of dialogue. The preview shows the full first crossing and highlights from the rest.

![Pip and Moss travel between the seven islands](docs/crossing.gif)

## Island guide

All abilities are available from the start. Use the number keys on the title screen to practice the trickiest crossings.

| Key | Island | Tip |
| --- | --- | --- |
| 1 | Salt Quay | Stomp crabs from above. Look up for the first stamp. |
| 2 | Kite Mill | Ride the blue ferries and time your jumps around the moths. |
| 3 | Ember Reef | Walk onto spring buds. Sing to clear incoming cannon fire. |
| 4 | Gust Pass | Double jump and dash to cross the gaps. Move when an owl flashes to dodge its dive. |
| 5 | Rain Garden | Glide from the high ledges. Watch for frogs leaping between their landing spots. |
| 6 | Storm Docks | Shield just before the spikes. Puffers inflate before firing three shots at once. |
| 7 | Sun Spire | Combine your moves for the last climb to Dawn. |

## Getting home

- Collect **three gold notes** on each island, then approach the bell. Each note restores three hearts and plants a checkpoint flag. The HUD arrow points toward a missing note.
- Stomp enemies or sing to scatter them. The blue line under the hearts shows when the next song is ready. A flashing cannon is about to fire.
- Dash through foes or across gaps. You get one dash in the air. Landing restores it after a short cooldown. Gliding slows your descent and ends when you land.
- The shield recharges four seconds after you activate it. You can still fall into the sea while shielded. The plain text HUD shows cooldowns in seconds.
- Find a red postage stamp on each island for a different ending. Stamps survive island restarts. Progress lasts for the current run.

## Development

The game uses Crossterm for keyboard events, resizing and terminal setup. Physics runs at 120 fixed steps per second. The renderer packs a 2 × 4 dot grid into each cell and writes changed runs at up to 60 frames per second.

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The tests include a complete route through all seven islands collecting 21 notes and seven stamps. They also cover abilities, enemy behavior, checkpoints, input, practice mode, both text styles and both endings.
