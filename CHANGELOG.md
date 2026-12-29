# Changelog

## [0.6.0](https://github.com/friesoft/tuxfighter/compare/v0.5.0...v0.6.0) (2026-12-29)


### Features

* add clear campaign mission progression and enemy level-up scaling ([f45dff3](https://github.com/friesoft/tuxfighter/commit/f45dff3baa4f24ec1a45a3ad0400cf066c761052))
* add web release metadata, new game reset, ranking/history, in-lane rescue cars, and split renovate PRs ([19d189b](https://github.com/friesoft/tuxfighter/commit/19d189b8fa7ca61a34df0d8c14d3bcd229cf9299))
* **icons:** unify Android, Flatpak, Desktop, and Web icons with iOS AppIcon ([c56ba7c](https://github.com/friesoft/tuxfighter/commit/c56ba7c13d8d999b018e96c2b98de9611659b05a))
* **ios:** add universal iOS/iPadOS implementation and unsigned sideload IPA CI build ([bd8253d](https://github.com/friesoft/tuxfighter/commit/bd8253d10a428c607b2bad9d1b321531a505162a))
* upgrade SpeedPad overclock visuals and CaptureRelay auto-turret/supply drops ([96d542a](https://github.com/friesoft/tuxfighter/commit/96d542aa01be052172d481d88ab95aca127623a7))
* **visuals:** distinct 3D weapon munitions and balanced scene lighting ([b565476](https://github.com/friesoft/tuxfighter/commit/b565476f53fda142fcc795c329a5f5064e0d4dc7))


### Bug Fixes

* **android,ui,world:** fix Android text input, declutter battlefield, and simplify menus ([cbb83e8](https://github.com/friesoft/tuxfighter/commit/cbb83e89b1994a0954a0436969fbf29ce8f41766))
* **ci:** decouple GitHub Pages release deploy and prevent Android versionCode collision ([1fe759a](https://github.com/friesoft/tuxfighter/commit/1fe759ab0be2014b6d686c5fbbb51fba83ddc8e4))
* **input:** open native/mobile keyboard for player name field ([6a7ada7](https://github.com/friesoft/tuxfighter/commit/6a7ada74e94b28df24e07aa074f5c42e12400c70))
* **ios:** use borderless fullscreen and sync UIWindow bounds to prevent zoomed/cropped viewport ([309323f](https://github.com/friesoft/tuxfighter/commit/309323fe0282b8e4f00106b18a434dffabacd7e3))
* **world:** anchor street, terrain, trees, and houses cleanly to a stationary battlefield ([ddf254a](https://github.com/friesoft/tuxfighter/commit/ddf254aa911cb6e287263e99263e81a800dd0d1b))


### Performance Improvements

* **web:** optimize iOS Safari WebGL2 high-stage frame rate ([066b2c3](https://github.com/friesoft/tuxfighter/commit/066b2c30c1bdc159b6b51314d1a29466560422ed))

## [0.5.0](https://github.com/friesoft/tuxfighter/compare/v0.4.0...v0.5.0) (2026-12-27)


### Features

* **ui:** hand-painted Nano Banana icons for remaining 6 perks ([72b942b](https://github.com/friesoft/tuxfighter/commit/72b942ba2357291a38e1b4f34b954a7e7381b1db))


### Bug Fixes

* **render:** face heroes forward up the lane, enemies toward player & fix jetpack/showroom yaw ([c235d2d](https://github.com/friesoft/tuxfighter/commit/c235d2d3eb5a78028ac11030798660b62a4fec18))

## [0.4.0](https://github.com/friesoft/tuxfighter/compare/v0.3.0...v0.4.0) (2026-12-26)


### Features

* add 10 enemies with lore, 15 system-defense stages, bestiary skill cards, and icon-driven menus ([5466724](https://github.com/friesoft/tuxfighter/commit/54667245577e808a5443dec307a4db10d2cfd5d0))
* add 10 wildly distinct animated stage and seasonal 3D worlds ([a21cf3c](https://github.com/friesoft/tuxfighter/commit/a21cf3c4f7d571e672ac27e6e17918a2ca39f378))
* add active shield, pinch zoom, showroom swipe, dev menu, and UI/road polish ([c36c362](https://github.com/friesoft/tuxfighter/commit/c36c3625262f2716ea8a3363ecbbf2612803533c))
* add Blender 3D glTF models, skeletal animations, and 5-biome world vistas ([9787ad7](https://github.com/friesoft/tuxfighter/commit/9787ad7f524cda94e7b1384f20bf703d2e6eb4de))
* add distributed squad firing, varied destroy VFX, improved hero march, and enemy attacks ([2da9b23](https://github.com/friesoft/tuxfighter/commit/2da9b23de215059cf4890296df321cc6cf6b9ced))
* add painted 9-slice UI chrome, rendered portraits, trophy medallions, and drag-to-rotate 3D showroom ([2bfc790](https://github.com/friesoft/tuxfighter/commit/2bfc79045f4d45ba47091cf02361f6a100d2bd9a))
* add tactical enemy AI formations, counter-fire, and difficulty/power-up rebalance ([7b375ff](https://github.com/friesoft/tuxfighter/commit/7b375ffeb6ed53356b3b8ed7cab8c3a27abd9ddc))
* massively boost 3D model and world detail with PBR maps, AO baking, 7 new world/prop GLBs, parallax terrain, gantries, and cascade shadows ([adf74d4](https://github.com/friesoft/tuxfighter/commit/adf74d448674caee2173bba00a292166e4d8cce0))
* **models:** painterly PBR albedo maps & portrait-faithful 3D model overhaul ([0f3a7b2](https://github.com/friesoft/tuxfighter/commit/0f3a7b2134e2f2a4879b54a51f186c82c08f845d))
* **ui:** replace boxy chrome & icons with hand-painted Nano Banana art ([a9565bb](https://github.com/friesoft/tuxfighter/commit/a9565bb117f865b0e5fb2d0cbe937331c1a355c1))
* unified 3D weapon showroom, post-stage mini showroom, fork bombs, visual perks, and rebalancing ([2b7e913](https://github.com/friesoft/tuxfighter/commit/2b7e9139e4b40efdf8c407208739613d9034121c))
* **visuals:** 3x asset budget, high-res textures & seamless snow world ([ac41496](https://github.com/friesoft/tuxfighter/commit/ac4149619eb44e806787dceda65c36e5f594ed01))
* **visuals:** upgrade 3D models to match painted portraits, fix UI padding & add visual star/kill displays ([68425d2](https://github.com/friesoft/tuxfighter/commit/68425d242ccb2128ba6910380b3ccdc711b9d8ec))


### Bug Fixes

* allow border shooting, fix 9-slice menu padding and title layout, enable menu scrolling, boost bolt visibility, and add Back navigation ([a53e967](https://github.com/friesoft/tuxfighter/commit/a53e96797a2f5d7ea42b94df772fcf2420754b92))
* disable default shadow maps on WebGL2 and update Playwright E2E click target ([b0ac389](https://github.com/friesoft/tuxfighter/commit/b0ac389839b28bb3f1d2de7509c49d00b940b175))
* harden crash safety, satin materials, compact weapon card, HUD insets & Android predictive back ([d7b1d61](https://github.com/friesoft/tuxfighter/commit/d7b1d617b45f3900ffd566121421340b8ef83f8d))
* **visuals:** restore previous 3D models and dial back HDR bloom ([703f324](https://github.com/friesoft/tuxfighter/commit/703f324ee40e9c41eaea1223f03769b288b04f95))

## [0.3.0](https://github.com/friesoft/tuxfighter/compare/v0.2.3...v0.3.0) (2026-12-24)


### Features

* add 5 long-term fun pillars and visual card overhaul for achievements and menus ([806027c](https://github.com/friesoft/tuxfighter/commit/806027c648b4b2626dd1dd024f7c9ec81c42b80b))
* add interactive 3D Enemy Showroom with encounter unlocks, turntable, and lore ([a306f14](https://github.com/friesoft/tuxfighter/commit/a306f1450635f9e3f012d35cb9c0836cb1175e4e))
* **gameplay:** active animated Team-Up mate combat, damage stats, and Stage Crest HUD ([1499589](https://github.com/friesoft/tuxfighter/commit/1499589be5b5738742de01ac046169314d2fde91))

## [0.2.3](https://github.com/friesoft/tuxfighter/compare/v0.2.2...v0.2.3) (2026-12-23)


### Bug Fixes

* **web:** detect Safari WebGPU WGSL incompatibility and harden WebGL2 for iOS ([31f51a6](https://github.com/friesoft/tuxfighter/commit/31f51a6a90cafb69622991e6bea57fcb1a70bbf1))

## [0.2.2](https://github.com/friesoft/tuxfighter/compare/v0.2.1...v0.2.2) (2026-12-23)


### Bug Fixes

* **web:** build separate pure WebGPU and WebGL2 WASM bundles with dynamic loader ([7ca875e](https://github.com/friesoft/tuxfighter/commit/7ca875e431ed5301eb2b8a45d92c2cf612d44889))

## [0.2.1](https://github.com/friesoft/tuxfighter/compare/v0.2.0...v0.2.1) (2026-12-23)


### Bug Fixes

* **ci:** call publish-release.yml via workflow_call from release-please.yml ([eddc66e](https://github.com/friesoft/tuxfighter/commit/eddc66e2ad80dfb066f22bd6b4439ab7371648eb))
* **web:** probe WebGPU adapter/device and auto-fallback to WebGL2 for Linux Flatpak & iOS Safari ([2ce196a](https://github.com/friesoft/tuxfighter/commit/2ce196a589c72c200b177c1782d6c533470b2ba0))

## [0.2.0](https://github.com/friesoft/tuxfighter/compare/v0.1.0...v0.2.0) (2026-12-23)


### Features

* add 10-stage campaign, CVE bosses, Repository shop UI, procedural audio, VFX & CI fixes ([b76dcc7](https://github.com/friesoft/tuxfighter/commit/b76dcc7ef92da90bb6aa14b9b269ff25a5b7f025))
* add Defender Garrison, vertical scrolling highway, Tux remodel, animations, UI font/icons, and Android app icon ([96dc50c](https://github.com/friesoft/tuxfighter/commit/96dc50c2b5e82fcf25e3b9632d5e3902fe2f5b98))
* add destructible solid walls, coin-flip weapon showcase, Start Menu return, and overhauled 3D enemies ([ef71f81](https://github.com/friesoft/tuxfighter/commit/ef71f81df4ec547fa7318f32f708bb46ac1d2706))
* add onboarding briefing, stage CVE debriefs, weapon shot VFX, firewall breach, Editor paths & Distro wheel ([9c9e170](https://github.com/friesoft/tuxfighter/commit/9c9e170045f3c745878fae1c3ddd756b07001b67))
* add seasonal events, endless rolling mode, achievements, German i18n, GitHub Pages deploy, and Android compileSdk 37 fix ([b12a8c4](https://github.com/friesoft/tuxfighter/commit/b12a8c46355bb0a4c5daa0a72b605adf142a5f2f))
* add Title screen, mid-run weapons, power-downs, juggernauts, and mobile 3D wave bosses ([4132f21](https://github.com/friesoft/tuxfighter/commit/4132f21a1ca4dc974eba9746473267bb614e13e5))
* bootstrap TuxFighter Bevy 0.20 workspace, PBR 3D app, multi-platform targets & CI ([8a521e9](https://github.com/friesoft/tuxfighter/commit/8a521e9a6a62f9e38a77d1eaed97cabdd52a0250))
* Phase 1 AAA approachability & combat juice (playable Stage 0 warm-up, Friendly/Hacker labels, Difficulty modes, hitstop, slow-mo, floating popups, 3-star ratings) ([0ed9c47](https://github.com/friesoft/tuxfighter/commit/0ed9c4783f7c1a93c2894a8496ece22eb12e542a))
* Phase 2 adaptive soundtrack, per-weapon Foley, Tux chirps, wheel peg ticks & Android JNI haptics ([2dea3c9](https://github.com/friesoft/tuxfighter/commit/2dea3c96343d2c3f1331098213d32656fcba762a))
* Phase 3 five 3D Campaign Biomes, grounded contact shadows, Tux Hero Scarf & live Title showcase camera ([672d414](https://github.com/friesoft/tuxfighter/commit/672d414a7184783ffdf1c972b066eb471a583c3e))
* Phase 4 telegraphed Boss hazard rings, Flow combo multiplier & 5-Biome 3-Star World Map ([ec4c1ce](https://github.com/friesoft/tuxfighter/commit/ec4c1cecd18da1d9538d6d7d8f063c6efc9b3c4b))
* Phase 5 full Gamepad/Steam Deck support, collectible Security Field Guide Codex & unlockable Tux Scarf cosmetics ([6cfce47](https://github.com/friesoft/tuxfighter/commit/6cfce47950fff7502103032bf5c7068bdea31308))
* unify Tux Squad fighters/defenders, fire plasma munition bolts, scroll & vanish gates, and fix portrait HUD ([6e4f011](https://github.com/friesoft/tuxfighter/commit/6e4f011c18228b3194cf03b2e1e411a7870d29a2))


### Bug Fixes

* **android:** pass --platform 26 to cargo-ndk for libaaudio linking ([758253c](https://github.com/friesoft/tuxfighter/commit/758253c0a84a49cb30baa862432c510580a669ae))
* **android:** pin Kotlin 2.5.0 on Gradle classpath for Java 25 JVM target ([1cf0de3](https://github.com/friesoft/tuxfighter/commit/1cf0de34be2bc73c7decf911a04c4092cc867147))
* **ci:** create immutable-safe draft-then-publish snapshot releases and upgrade artifact actions ([9008c40](https://github.com/friesoft/tuxfighter/commit/9008c40f9e9fe59d530934c1626c1b3b29a31d52))
* **ci:** enable Bevy android-game-activity feature and Trunk wasm-opt bulk-memory flags ([176de99](https://github.com/friesoft/tuxfighter/commit/176de9996c52facb1cb8c30a8550d0ff03d089bd))
* **deps:** update dependency org.jetbrains.kotlinx:kotlinx-coroutines-android to v1.11.0 ([51cb1ef](https://github.com/friesoft/tuxfighter/commit/51cb1ef564ee3fef4fc03d725194cc7510cf1d58))
* **deps:** update dependency org.jetbrains.kotlinx:kotlinx-coroutines-android to v1.11.0 ([20aa317](https://github.com/friesoft/tuxfighter/commit/20aa317c51fc3640ab3e871d564c181add157379))
* fix Android WAV audio crash & relaunch, overhaul 3D visuals and declutter HUD ([a90f47a](https://github.com/friesoft/tuxfighter/commit/a90f47a4fcce0cfbbf28c61593776c4f6862c5fc))
