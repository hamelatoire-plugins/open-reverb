# Open Reverb

An algorithmic stereo reverb in VST3 and CLAP formats (plus Audio Unit on macOS), written in
Rust with [nice-plug](https://codeberg.org/RustAudio/nice-plug) and egui: 29 modes from tight
rooms to vast modulated spaces, plates, vintage and lo-fi digital sounds and a gated mode, with
a decay that follows its knob, a lossless freeze, ducking, and a display that draws the decay.

<img src="docs/screenshots/plugin.png" alt="Open Reverb's simple view in Concert Hall mode: the SIMPLE and ADVANCED switch and the preset menu in the header, the decay display with the early reflections as stems after the pre-delay and the late reverb falling in a straight line in dB, with a steeper line for the highs; input, output and duck meters with a dry/wet bar; and one row of knobs: pre-delay with its MS/SYNC switch, size, decay, damping, freeze, low cut, high cut and mix, with a line naming what the advanced view adds" width="760">

- **Simple and advanced views.** The simple view shows the controls most mixes need: the mode,
  pre-delay, size, decay, damping, freeze, low and high cut and mix. The advanced view adds
  diffusion, early/late, modulation rate and depth, duck, width and output. Hidden controls keep
  working, and the simple view names any that are changed, so nothing shapes the sound out of
  sight. The view is saved with the session.

<img src="docs/screenshots/advanced.png" alt="Open Reverb's advanced view: the space, decay, tone, modulation and output sections with every knob, including diffusion, early/late, modulation rate and depth, duck, width and output" width="760">

- **8 factory presets** from the header's menu, in both views: Small Room, Short Ambience, Drum Room, Gated
  Drums, Vocal Plate, Concert Hall, Cathedral and Dark Ambient Tail. A preset sets everything
  but the mix and output, goes through the host so it can be undone, and the menu shows
  **Custom** once a knob moves.
- **User presets** in the same menu: **Save** keeps the current settings as a preset of your own,
  **Delete** removes one, and **Folder** opens where they are kept: `Documents\Hamelatoire\Open Reverb\Presets`
  on Windows, `~/Documents/Hamelatoire/Open Reverb/Presets` on Linux and
  `~/Library/Audio/Presets/Hamelatoire/Open Reverb/Presets` on macOS. Each preset is a plain JSON file
  you can copy or share. Like a factory preset, it leaves the mix and output alone
  ([ADR 0018](docs/adr/0018-user-presets.md)).
- **29 modes** in six groups, chosen from a menu or stepped through with the arrows:
  - **Rooms:** Room, Large Room, Dense Room, Bright Room, Dark Room (lo-fi, 11 kHz, 14-bit),
    Smooth Room, Ambience.
  - **Chambers:** Chamber, Large Chamber, Dark Chamber, 70s Chamber (10 kHz, 12-bit).
  - **Halls:** Concert Hall, Bright Hall, Dirty Hall (8 kHz, 10-bit), Chaotic Hall (deep random
    pitch drift), 80s Digital (lush, chorused, 9 kHz, 12-bit), Cathedral, Sanctuary.
  - **Plates:** Plate, Smooth Plate, Dirty Plate, on their own figure-of-eight plate tank.
  - **Spaces:** Ambient, Random Space, Smooth Random, Chorus Space, Dark Space, Dense Space,
    Deep Space.
  - **Special:** Nonlinear, a gated reverb that holds a dense burst, then stops dead.
- **Pre-delay** from 0 to 2 s, or **synced** to the host's tempo from 1 bar to 1/32 (straight,
  dotted or triplet).
- **Size** scales every reflection and line from a quarter to twice the mode's own.
- **Decay** (RT60) from 0.2 to 20 s: the measured decay follows the knob at every size and in
  every mode. **Damping** makes the highs die up to ten times faster.
- **Diffusion** (a sharp, echoey onset or a smooth one) and the **early/late** balance.
- **Modulation** rate and depth: the lines wander, smoothly or at random depending on the mode,
  to keep long tails from ringing metallically.
- **Low cut** and **high cut** on the reverb only.
- **Freeze** holds the tail forever, without loss and without blowing up, and lets no new sound
  in.
- **Duck** pushes the reverb down while you play and lets it bloom in the gaps. **Width** from
  mono to twice as wide, **Mix** (the dry stays at full level up to 50%, the reverb is at full
  level from 50%; at 0% the dry signal comes through bit for bit) and **Output** gain.
- A **decay display**: the early reflections, the late reverb's build and fall, the highs'
  faster fall, the gate in the gated mode, and the reverb's level now, plus **input, output and
  ducking meters**.
- Mono or stereo, with no latency. Drag the corner to resize the window. Drag a knob up or down
  to turn it, hold Shift for fine steps, and double-click to reset it. Values can be typed in
  the host, such as `30 ms` or `2.5 s`.

## How it works

The input goes into a pre-delay line, where the early reflections are tapped, then through four
allpass diffusers per side into the late reverb. Most modes run a 16-line feedback delay network
mixed by an orthogonal Hadamard matrix, with a gain per line set from its length and the decay
time, and a damping low-pass per line. The plates run a figure-of-eight tank after Dattorro's
published plate, and the gated mode a cloud of 48 taps. Each mode is a set of numbers for one of
those engines: lengths, early reflections, diffusion, onset, wander, brightness, and for the
lo-fi modes bandwidth and bit depth. The reverb then goes through the low and high cuts,
ducking and width, and is mixed with the untouched dry signal.
[`src/space.rs`](src/space.rs) holds the modes, [`src/reverb.rs`](src/reverb.rs) the network and
the signal path, [`src/plate.rs`](src/plate.rs) the plate tank, and [`src/line.rs`](src/line.rs)
and [`src/sync.rs`](src/sync.rs) the building blocks, each with its own tests. Nothing is
allocated on the audio thread.

Decisions behind the design, and the alternatives that were turned down, are recorded in
[`docs/adr/`](docs/adr). Check there before changing how something works. An ADR marked
`proposed` isn't built on `main` yet.

## Building

```sh
cargo xtask bundle reverb --release
```

This writes `target/bundled/OpenReverb.vst3` and `OpenReverb.clap`. On Windows, copy them to
`C:\Program Files\Common Files\VST3` and `C:\Program Files\Common Files\CLAP`, or use the
installer below.

Every push to `main` and every pull request is built for Windows, Linux and macOS (universal:
Apple Silicon and Intel) by `.github/workflows/build.yml`. The bundles are attached to each run
as artifacts. A pull request that only changes the website or documentation (`site/`, `docs/`,
`.claude/`, `.github/workflows/pages.yml` or any `.md` file) skips the build steps, so its
required checks pass at once.

The macOS build also has `OpenReverb.component`, an Audio Unit for Logic, GarageBand and other
hosts that only load Audio Units. It's the CLAP wrapped with
[clap-wrapper](https://github.com/free-audio/clap-wrapper), with the CLAP inside it, so it works
on its own. To build it on a Mac, run `./au/build.sh` after
`cargo xtask bundle-universal reverb --release`. CI checks it with Apple's `auval`.

The macOS builds aren't signed, so macOS blocks them at first. After copying them to
`~/Library/Audio/Plug-Ins/VST3`, `~/Library/Audio/Plug-Ins/CLAP` and
`~/Library/Audio/Plug-Ins/Components`, clear the quarantine flag with
`xattr -dr com.apple.quarantine` on each bundle.

There's also a standalone app:

```sh
cargo run --release --bin reverb-standalone -- --input-device ""
```

An empty `--input-device` lists the available inputs. Pass one of the names to process it. If
WASAPI complains about the buffer size, pass `--sample-rate` and `--period-size` to match the
interface, such as `--sample-rate 44100 --period-size 1024`. The standalone has no transport,
so a synced pre-delay is measured at 120 BPM.

### Installing on Windows with the wizard

Download `open-reverb-<version>-windows-setup.exe` from the
[latest release](https://github.com/hamelatoire-plugins/open-reverb/releases/latest) and run
it. It asks for administrator rights, then has a checkbox for each format: VST3 goes to
`C:\Program Files\Common Files\VST3` and CLAP to `C:\Program Files\Common Files\CLAP`. Run it
again to update. The installer isn't signed, so SmartScreen may warn about it. Choose
"More info", then "Run anyway".

To build the installer yourself, install [Inno Setup](https://jrsoftware.org/isinfo.php) 6,
bundle the plugin, then run `installer/windows/build.ps1`:

```powershell
cargo xtask bundle reverb --release
./installer/windows/build.ps1
```

It writes the installer to `target/installer/`.

### Installing on macOS with the installer

Download `open-reverb-<version>-macos.pkg` from the
[latest release](https://github.com/hamelatoire-plugins/open-reverb/releases/latest) and open it.
Choose **Customize** to untick formats. The plugin (universal: Apple Silicon and Intel) goes to
`/Library/Audio/Plug-Ins/VST3`, `.../CLAP` and `.../Components` (the Audio Unit),
so the installer asks for an administrator password. Open a newer one to update.

The package isn't signed or notarized yet, so macOS refuses to open it at first:

- **macOS 15 Sequoia and later:** click **Done**, open **System Settings → Privacy & Security**,
  scroll down to the message about the package and click **Open Anyway**, then confirm with your
  password.
- **macOS 14 and earlier:** Control-click (or right-click) the package in Finder, choose
  **Open**, then **Open** again in the dialog.

Plugins installed by the package aren't quarantined, so they load without the `xattr` step the
zip needs. If you copied the plugin to `~/Library/Audio/Plug-Ins` before, delete that copy so
your host doesn't list it twice. macOS has no uninstaller for packages: to remove the plugin,
delete its bundles from the folders above, then forget its receipts:

```sh
pkgutil --pkgs | grep com.hamelatoire.open-reverb
sudo pkgutil --forget com.hamelatoire.open-reverb.vst3   # and .clap, .au
```

To build the package yourself on a Mac, bundle the plugin and the Audio Unit as above, then run
`./installer/macos/build.sh`. It writes the package to `target/installer/`. See
[ADR 0017](docs/adr/0017-macos-installer-with-pkgbuild.md).

### Installing on Linux with a package

Each release has a package for each distribution family, from the
[latest release](https://github.com/hamelatoire-plugins/open-reverb/releases/latest):

- Debian and Ubuntu: `open-reverb-<version>-linux-amd64.deb`, with `sudo apt install ./<file>`
- Fedora: `open-reverb-<version>-linux-x86_64.rpm`, with `sudo dnf install ./<file>`
- Arch: `open-reverb-<version>-linux-x86_64.pkg.tar.zst`, with `sudo pacman -U ./<file>`

The plugins go to `/usr/lib/vst3/OpenReverb.vst3` and `/usr/lib/clap/OpenReverb.clap`, where hosts
look by default. Installing needs root. Remove the plugin with the same package manager:
`sudo apt remove open-reverb`, `sudo dnf remove open-reverb` or `sudo pacman -R open-reverb`.

Without root, copy the bundles into `~/.vst3` and `~/.clap` from the zip instead. Then your host
may list the plugin twice if the package is installed too.

To build the packages yourself, bundle the plugin, then run `./installer/linux/build.sh`. It
builds whichever of `dpkg-deb`, `rpmbuild` and `makepkg` is installed, and writes to
`target/installer/`. Run `makepkg` as a normal user. See
[ADR 0019](docs/adr/0019-linux-packages.md).

## Tests

```sh
cargo test --lib
```

The tests check that mix 0 passes the input through bit for bit (negative zero, denormals, NaN
and loud peaks included) in every mode, frozen or not, that the dry signal is never delayed, the
mix and balance laws, that the measured RT60 of every mode follows the decay knob within 15% at
0.5, 2 and 6 s, that damping shortens the highs, that freeze holds a tail within 0.1 dB for 10 s,
lets no input in and stays bounded in every mode at the deepest settings, that the output stays
bounded with full-scale noise at the largest size and longest decay, that a long decay dies
away, that nothing produces NaNs or denormals at extreme settings or at 22.05 to 192 kHz, that
the early reflections arrive where the display draws them, that the gated mode stops dead, that
the lo-fi modes round to their bit depth, that random and smooth wander differ, width,
ducking, each mode's level, that size changes glide without clicks, the Hadamard matrix, the
LFO, the damping filter, the modes' voicings, the note lengths, the interpolation, allpasses and
filters, that every factory preset names real parameters in range and runs cleanly, that the
preset menu recognises an applied preset until a knob moves, that the simple view names the
hidden controls that are changed, that the view is saved with the session, and that processing
never allocates.

## Releases

To publish a [release](https://github.com/hamelatoire-plugins/open-reverb/releases), add a
label to the pull request before merging it:

| Label           | Example         |
| --------------- | --------------- |
| `release:patch` | 0.1.4 → 0.1.5   |
| `release:minor` | 0.1.4 → 0.2.0   |
| `release:major` | 0.1.4 → 1.0.0   |

A merge without one of these labels publishes nothing. The release has the VST3 and CLAP
bundles for Windows, Linux and macOS attached, the Audio Unit in the macOS zip, and the Windows and macOS
installers, and the Linux packages (.deb, .rpm and Arch). To publish a specific version, push a tag such as `v0.2.0`. See
[ADR 0013](docs/adr/0013-release-label-on-the-pull-request.md).

After a release, run `/update-website` in Claude Code. The skill in
`.claude/skills/update-website/` compares the site in `site/` with what the release contains,
then opens a pull request for whatever is out of date.

## Licence

GPL-3.0-or-later; see `COPYING`.
