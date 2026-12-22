# TuxFighter

A Linux, Tux, and Open-Source themed 3D arcade swarm-siege game built with **Rust** and **Bevy 0.20**, targeting **Linux, Windows, Web (WebGPU), and Android (including foldables)**.

## Highlights
- **Smooth Stylized PBR 3D** with HDR Bloom and scalable quality presets.
- **High-Refresh-Rate Ready (>60 / 120 / 144 / 240+ FPS & Uncapped):** Decoupled `FixedUpdate` spatial-hash crowd simulation with per-frame `Transform` interpolation and selectable `PresentMode` (`VSync`, `Mailbox`, `Uncapped` via `[F]`).
- **Unlocked Orientation & Seamless Foldable Support:** Continuous aspect-ratio camera framing across narrow cover screens, portrait, unfolded square, landscape, and Android Jetpack `WindowManager` (`FoldingFeature`) tabletop/book postures without activity restarts.
- **Cute Unlockable Heroes & Team-Ups:** Play as **Cute Tux** paired with **Ferris**, **Konqi**, **Gopher**, **Wilber**, or **Beastie** for passive synergies and Duo Ultimates (*Rust in the Kernel*, *Goroutine Fork Bomb*, *Wayland Plasma Surge*, *Open Canvas*, *Zero-Copy Daemon Blitz*).
- **Mid-Match Power-Ups & CVE Incidents:** Smash Package Crates (`nice -n -20`, `| tee`, `chmod +x`, `Livepatch`, `iptables -j DROP`, `killall`) and counter real-world inspired Zero-Day vulnerabilities (*Root2Shell / React2Shell*, *Dirty Wrap*, *XZ Backdoor*, *TCP Use-After-Free*, *regreSSHion*, *Heartbleed*, *Log4Shell*).
- **10 Campaign Stages + Endless *Rolling Release* & *Daily Build*:** After Stage 10 (or directly from **The Repository**), continue infinitely with deterministic procedural arenas, rotating **Distro Biomes**, **Kernel Flag Mutators** (`--zero-day-storm`, `--overclock`, `--mirror-gates`, `--teamup-frenzy`, `--relay-rush`, `--heavy-monolith`), between-stage roguelike **Kernel Module** drafts, and Mega-Boss milestones every 5th stage.
- **Offline Seasonal Events:** Automatic calendar detection (including exact Gregorian Easter Computus) with **Christmas (*Kernel Frost*)**, **New Year (*Epoch Rollover*)**, **Easter (*Easter Egg Hunt*)**, **Halloween (*Zombie Process Night*)**, and **Linux Kernel Day (Aug 25)** — complete with 3D Tux cosmetics, themed arenas/particles, and a Settings override.
- **21 Cross-Platform Achievements & Google Play Games Services v2:** Tracked in Rust with in-game toasts and **The Repository** trophies view, plus an Android JNI bridge (`platforms/android/app/src/main/res/values/games-ids.xml`, dormant by default until Play Console IDs are added).
- **English & German Localization:** Auto-detects OS/Browser/Android locale (or toggle in **The Repository**), translating UI prose to German while keeping technical terms in English.

## Quick Start

### Run Headless Simulation Tests
```bash
cargo test -p tuxfighter_sim
```

### Run on Desktop (Linux / Windows)
```bash
cargo run -p tuxfighter_desktop
```
**Controls:** Drag mouse/touch or `A`/`D` + `Space` to fire, `TAB` for The Repository, `E` / `Shift` for Hero Team-Up Ultimate, `H` / `T` to cycle Primary & Partner Heroes, `F` to cycle VSync/Mailbox/Uncapped FPS mode, `P` / `Esc` to pause, `R` to restart.

### Build for Web (WASM + WebGPU)
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cd platforms/web && trunk serve
```

### Build Linux Flatpak
```bash
cargo build -p tuxfighter_desktop --release
flatpak-builder --user --install --force-clean flatpak-build-dir platforms/linux/flatpak/org.friesoft.tuxfighter.yml
flatpak run org.friesoft.tuxfighter
```

### Build for Android & Foldables (APK + AAB)
```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a --platform 26 -o platforms/android/app/src/main/jniLibs build -p tuxfighter_android --release
gradle -p platforms/android bundleRelease assembleRelease
```

## CI/CD, Releases & Dependencies
- **Build & Snapshot Pipeline:** [`.github/workflows/build.yml`](.github/workflows/build.yml) validates formatting, Clippy, and `tuxfighter_sim` tests, then builds Android **APK + AAB** (with `checksums.txt` & `apksigner` verification), Linux (**Flatpak** `.flatpak` + `.tar.gz`), Windows (`.zip`), and WebGPU bundles.
- **Automated Releases & GitHub Pages:** [`release-please`](.github/workflows/release-please.yml) manages semantic versions across Cargo and Android, triggering [`.github/workflows/publish-release.yml`](.github/workflows/publish-release.yml) which publishes release artifacts and deploys the live **WebGPU** site to **GitHub Pages** (`https://friesoft.github.io/tuxfighter/` — enable **Settings → Pages → Source: GitHub Actions** once).
- **Google Play Publishing & Play Games (Prepared, Disabled):** Both `build.yml` (internal track) and `publish-release.yml` (alpha track) include pre-wired Google Cloud Workload Identity Federation + `r0adkll/upload-google-play` steps gated behind `if: false && vars.ENABLE_PLAY_STORE_PUBLISH == 'true'`. To enable Play Games achievements, fill in `platforms/android/app/src/main/res/values/games-ids.xml` and set `gpgs_enabled` to `true`.
- **Dependency Updates:** Managed via [`renovate.json`](renovate.json) covering GitHub Actions (SHA-pinned), Cargo, and Android Gradle with patch auto-merge enabled.

## License
Licensed under the **GNU General Public License v3.0** — see [LICENSE](LICENSE).