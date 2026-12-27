<img src="docs/terminal.png" width="320" alt="VAY in copper and teal terminal blocks">

# VAY Engine 1.2.0-alpha.1

**Experimental branch** · [Test the 3D preview](docs/Preview.md) · [Stable 1.1.0](https://github.com/vaytechlounge/VAY-Engine/releases/tag/v1.1.0)

Build 2D games in a Rust editor with Lua scripting, Rapier physics and a wgpu renderer. Start with **Blank 2D scene** or open **Copper Crossing** to inspect a complete platformer. **Drop Lab** and **Signal Run** retain their dedicated editors.

[Windows downloads](https://github.com/vaytechlounge/VAY-Engine/releases) · [User guide](docs/Guide.md) · [Discussions](https://github.com/vaytechlounge/VAY-Engine/discussions) · [Discord](https://discord.gg/5cuchxRfgN) · [Contribute](CONTRIBUTING.md)

![Copper Crossing in the VAY scene editor, rendered headlessly](docs/editor.png)

**Try it in five minutes.** Open Copper Crossing, press Play and collect the pickups. Stop, move a hazard and play again. Use Projects & export to save a snapshot or export a standalone player. Only open trusted projects and scripts.

Run `bash scripts/vay.sh` or `cargo run --locked -- --banner` for the [source engraving](src/main.rs) without opening the editor. The launcher and toolbar logo use the same block lettering.

## Start here

[User guide](docs/Guide.md) covers installation, recovery, scene creation, collision settings, Lua callbacks, keyboard controls and game export.

| Entry point | Use |
| --- | --- |
| Blank 2D | Build a top-down game or platformer with up to 16 linked scenes. |
| Copper Crossing | Inspect a side-scrolling game with a follow camera, HUD and parented artwork. |
| Drop Lab | Edit a Rapier pegboard with animated sprites, sound and finish effects. |
| Signal Run | Paint terrain and change a timed collection game with Lua. |

## Windows builds

On pushes to main, [Engine checks](https://github.com/vaytechlounge/VAY-Engine/actions/workflows/ci.yml) builds optimized x64 binaries and retains the installer, portable editor and two standalone games for 14 days. These builds are unsigned. The installer is per-user. The portable editor writes to the working directory.

## Run on Windows

Install stable Rust with the MSVC toolchain and Visual Studio Build Tools with Desktop development with C++. Use a recent graphics driver. From PowerShell:

```powershell
git clone https://github.com/vaytechlounge/VAY-Engine.git
Set-Location VAY-Engine
cargo run --locked
```

On Debian or Ubuntu install build-essential, pkg-config and libasound2-dev alongside Rust. Run from a graphical session with a wgpu-compatible adapter. Audio is optional at runtime.

## Packaging and tests

From the repository root in PowerShell with Rust and Inno Setup 6 installed, use a fresh output directory for sample exports.

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
./target/release/vay-engine.exe --self-test
./scripts/package.ps1
./target/release/vay-engine.exe --export-sample dist
./target/release/vay-engine.exe --export-copper dist
./dist/SignalRun/vay-player.exe --check-game
./dist/CopperCrossing/vay-player.exe --check-game
```

The installer definition is in [packaging/VAY.iss](packaging/VAY.iss). The release workflow installs into a temporary directory, verifies the guide, runs the installed self-test and checks uninstallation. The self-test checks the template, logo, headless launcher drawing and scripted launch. The player check loads game data without a display. Neither replaces a desktop graphics and audio test.

Version 1 reads v0.9 single-scene builder projects as one-scene sequences. New project files can reference code and multiple scenes. Keep old backups when switching editor versions. The maximum serialized project size is 8 MiB.

## License and community

The engine and original examples use the [MIT license](LICENSE). See [VAY branding](BRANDING.md) for the logo and [third-party notices](THIRD_PARTY.txt) for Windows dependencies. Include the relevant notices with exported players. Report sensitive issues through the [security policy](SECURITY.md).

New to Rust? Try a tutorial, reproduce an editor issue or show us your first level in [Discussions](https://github.com/vaytechlounge/VAY-Engine/discussions).

## Architecture

- [Scene sequencing](src/builder/sequence.rs) maintains the ordered campaign while editing one active scene. [Recovery](src/recovery.rs) commits changed snapshots using same-directory renames.

- [Reusable objects](src/objects.rs) store a name, position, circular bounds and game-specific behavior. [Signal Run](src/signal.rs) uses these objects for its level and separate live state. [Project storage](src/project.rs) validates templates, snapshots and player bundles.

- [Simulation](src/lib.rs) owns a hecs world. Static discs have geometry. Moving discs also have a Rapier body handle and lifetime. The fixed 120 Hz loop caps elapsed time at 100 ms, limits active balls to 32 and removes stalled balls after 12 seconds.
- [Desktop application](src/main.rs) uses egui through eframe's wgpu backend. The [graphics module](src/graphics.rs) maps clicks through the camera and draws cached textures. The example draws shaded sprites, contact-style shadows and finish particles, scores exits and synthesizes tones with rodio. World coordinates span 16 by 9 units with Y increasing downwards.
- [Launch script](assets/launch.lua) returns a function from drop position to horizontal speed. Only embed trusted project scripts. The host clamps speed to 12 units per second in either direction.
- [Board](assets/board.json) stores gravity, bounce and up to 256 pegs. The loader rejects malformed settings and overlapping placements before replacing the running scene.

Run `cargo fmt --check`, `cargo test --locked` and `cargo build --locked` before merging. Tests exercise the simulation, scripting, scoring and headless editor geometry. Windows CI checks optimized packaging. Check GPU presentation, audio and the release build on a desktop.

## Roadmap

These are development goals. The current release focuses on 2D.

| Target | Focus |
| --- | --- |
| 1.2 | Improve physics editing, undo and sprite animation |
| 1.3 | Add project templates and explore a plugin API |
| 1.4 | Evaluate Steam distribution and desktop compatibility |
| 1.5 | Prototype a separate 3D viewport with depth testing and glTF |
| 2.0 | Extend the editor to 3D lighting and physics |

### 3D viewport experiment

Following [@ansh1325’s suggestion](https://github.com/orgs/community/discussions/216564#discussioncomment-20796290), this branch tests a separate offscreen 3D pass using the editor’s existing wgpu device and queue. Keep the 2D renderer unchanged.

Before adding glTF, orbit two overlapping cubes and verify that clicking the overlap selects the nearer cube. Repeat after resizing the panel and moving the window between displays with different scale factors. Check that existing 2D projects still open and play.

The design is open for [feedback on rendering and picking](https://github.com/orgs/community/discussions/216564).

Commercial VAY Studios games remain separate from the engine.
