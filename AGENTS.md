# Open Reverb

An algorithmic stereo reverb (VST3 and CLAP, plus an Audio Unit on macOS) in Rust, built with nice-plug and egui: 29 modes on three engines (a 16-line feedback delay network, a figure-of-eight plate tank and a gated tap cloud), free or tempo-synced pre-delay, size, decay, damping, diffusion, early/late balance, modulation, low and high cut on the wet signal, freeze, ducking, width, a dry/wet mix, factory presets and user presets saved as JSON files. `README.md` covers the features, how to build it and the release process. `docs/adr/` records why things are the way they are: read the ADR before changing what it covers. An ADR marked `proposed` isn't built on `main`.

## Commands

```sh
cargo test --lib                              # lines, filters, modes, plate and engine tests
cargo xtask bundle reverb --release           # target/bundled/OpenReverb.vst3 and .clap
cargo run --release --bin reverb-standalone -- --input-device ""
```

Check changes to the editor in a host or the standalone, since the tests only cover the processing. Listen to changes to a mode, the network or the plate on real material too (drums, vocals, guitar, pads): the tests check decay times, levels and stability, not how it sounds.

## Where things are

- `src/space.rs`: the modes, their voicings and groups (ADR 0004), the early reflections (ADR 0005) and the gated cloud's taps (ADR 0011).
- `src/reverb.rs`: the engine: the pre-delay and diffusers (ADRs 0005, 0006), the network (ADR 0003), modulation (ADR 0008), freeze (ADR 0007), the gated cloud, the lo-fi rounding, and the wet filters, ducking, width and mix (ADR 0009).
- `src/plate.rs`: the plate tank (ADR 0010).
- `src/line.rs`: the delay line with Hermite interpolation, the allpass, and the wet filters. `src/sync.rs`: the note lengths and the tempo fallback (ADR 0006).
- `src/presets.rs`: the factory presets (ADR 0016). Choices are stored by index, so reordering the modes means updating its constants.
- `src/user_presets.rs`: the user presets, JSON files in the Documents folder (ADR 0018), copied unchanged from open-lofi (its ADR 0016). Its `user-preset` persisted field is the name of the last one loaded or saved.
- `src/lib.rs`: parameters, the host tempo, what the editor reads and which hidden controls the simple view names (`hidden_changes`). `src/editor.rs`: the window, its simple and advanced views (ADR 0017) and the decay display.
- `installer/`: the Windows wizard (`windows/`, ADR 0014), the macOS package (`macos/`, ADR 0017) and the Linux packages (`linux/build.sh`: .deb, .rpm and Arch, system-wide, ADR 0019).

## Rules the code depends on

- **Real-time safe `process`:** allocate nothing in `process` and never lock on the audio thread. Every line is allocated in `activate`, for the longest setting. `assert_process_allocs` fails debug builds that allocate in `process`, and `processing_never_allocates` makes the same check in the tests; keep it passing.
- **Mix 0 is bit-transparent and there's no latency:** the dry path is never delayed or filtered (`mix_zero_is_bit_transparent`, `the_dry_signal_is_not_delayed`, ADR 0006).
- **The decay knob is the RT60:** line gains come from `line_gain`, the plate's from the same with its measured stretch (`measured_rt60_follows_the_decay`, which covers every mode). Every loop gain stays below 1 except when frozen.
- **Freeze is lossless and bounded:** frozen, the gains are exactly 1, the damping is open and the wander stops, so reads are whole-sample and exact; every state is held within `LIMIT` (`freeze_sustains_without_blowing_up`, `freeze_stays_bounded_with_loud_input_and_every_setting`, ADR 0007).
- **The display matches the sound:** the early reflections, the gated taps, the damping and the decay are drawn from the same functions the engine uses (`early_taps`, `gated_taps`, `Voicing::damping`, `high_decay_s`). Change both together.
- **No NaNs or denormals out:** non-finite input and settings are treated as silence or defaults, and every state is flushed (`no_nans_or_denormals_at_extreme_settings_or_sample_rates`).
- **Saved identities are permanent:** hosts save the parameter `#[id]`s, the mode `#[id]`s in `src/space.rs`, the note lengths' in `src/sync.rs`, `CLAP_ID`, `VST3_CLASS_ID`, the AU's manufacturer and subtype codes in `au/CMakeLists.txt` (ADR 0015), the installer's `AppId` (ADR 0014) and the macOS package identifiers (ADR 0017) and the Linux package names (ADR 0019). Renaming one breaks every saved session or install, so add new ones beside the old ones.
- **Mode names are generic:** describe the sound, never a product or a brand (ADR 0004).
- **GPL-3.0-or-later:** the project's licence (ADR 0002). A new dependency needs a GPL-compatible licence.

## Pull requests

- `main` only accepts pull requests, and a ruleset requires the checks `Build windows`, `Build linux` and `Build macos-universal` by name. Renaming the build job in `.github/workflows/build.yml` means updating the ruleset. Auto-merge is on, so a pull request can be set to merge once those checks pass.
- A merged pull request publishes a release only when it has a `release:patch`, `release:minor` or `release:major` label (ADR 0013). Leave the label to the user unless they name one.
- Commit with the GitHub noreply address. The repository is public, so personal email addresses, local paths and credentials stay out of commits.
- Stage files by exact path.
- Show visible changes with screenshots in the pull request description. For changes with nothing visible, say so instead.
- After a release, `/update-website` brings `site/` up to date with it.
