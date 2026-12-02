---
status: accepted (built)
---

# User presets are JSON files in a per-user folder

Users can save the current settings as a preset of their own, load it later from the same **Preset** menu as the factory presets ([ADR 0016](0016-factory-presets.md)), and delete it. The design is the one Open Lo-fi uses (open-lofi ADR 0016): all of the file handling is in `src/user_presets.rs`, which has nothing specific to Open Reverb. The plugin passes in its name, its CLAP ID, the parameters a preset leaves alone (`presets::KEPT`) and its factory presets. Every Hamelatoire plugin copies that file unchanged, since the plugins share no crate.

## Where the files go

One file per preset, `<name>.json`, in:

| System  | Folder                                                    |
| ------- | --------------------------------------------------------- |
| Windows | `Documents\Hamelatoire\Open Reverb\Presets`               |
| Linux   | `~/Documents/Hamelatoire/Open Reverb/Presets` (the XDG documents folder, else `~/.local/share`) |
| macOS   | `~/Library/Audio/Presets/Hamelatoire/Open Reverb/Presets` |

Documents is where people look for their own files and what they back up, and it's the same folder for every host, format (VST3, CLAP, AU) and plugin version. On macOS, `~/Library/Audio/Presets` is Apple's place for audio presets. The editor's Folder button opens the folder in the file manager. Plain files can be copied, shared, synced and put under version control; a preset is shared by sending the file.

## The file

```json
{
  "format": 1,
  "plugin": "com.hamelatoire.reverb",
  "name": "My Hall",
  "values": { "algorithm": 11.0, "decay": 4.5, "width": 1.2, "mix": 0.3 }
}
```

- `values` has every parameter, by its `#[id]`, as a **plain** value: the units the knob shows, switches as 0 or 1, choices by their index. The factory presets use the same form, so a saved preset stays meaningful if a range or skew changes.
- The file name is the preset's name in the menu, so renaming a file renames the preset. `name` only brings back characters a file name can't hold.
- `plugin` is the CLAP ID, so a file dropped in another plugin's folder is skipped.

## Compatibility

- **Unknown IDs are ignored** (a newer version's parameters, or a removed one). **Missing IDs go back to their default**, like a factory preset that leaves a parameter out, so loading a preset always gives the same sound.
- Unknown fields are ignored. `format` goes up only for a change older versions can't read, and they skip such files.
- A file that isn't valid JSON, has a value of the wrong type, has a newer `format` or another plugin's ID is skipped; the menu counts the skipped files. Nothing panics on a bad file.

## Behaviour

- Loading goes through the host (`GuiContext`), one gesture per parameter, like a factory preset, so it's undoable and automatable. The `KEPT` globals (mix and output) are saved in the file but left where they are on loading, the same rule as the factory presets (ADR 0016), so a preset keeps the user's send or insert balance.
- The menu shows the selected user preset's name while every parameter matches it, then the factory preset that matches, then "Custom".
- The selected user preset's name is a `#[persist]` field (`user-preset`), so it survives closing the editor and reloading the project. It's only written from the GUI thread and by the host's state loading, never read by `process`.
- Save asks for a name, prefilled with the selected preset's, and asks before replacing an existing file. The file is written to a temporary file and renamed, so a failed write never leaves half a preset. Delete asks first and removes the file.
- Names are made safe for every system's file names: `<>:"/\|?*` and control characters become `_`, no leading or trailing dot or space, Windows' device names (`CON`, `NUL`, `COM1`…) get a leading `_`, and at most 64 characters.
- All file access is on the GUI thread, when the editor opens, when the menu opens, and on Save, Delete and Folder. The audio thread never touches it.

## Considered Options

- **The host's own preset system:** it differs per host and format, doesn't move between hosts, and CLAP needs a preset-discovery factory nice-plug doesn't provide (ADR 0016).
- **Normalized values:** a range change would silently turn every saved preset into a different sound.
- **One file with every preset:** harder to share one preset, and one bad write loses them all.
- **A shared crate:** the plugins are separate repositories with no shared crate; a copied file with its tests keeps each repository building on its own.

## Consequences

- `src/user_presets.rs` has its own tests (save and load round trip, name sanitizing, unknown and missing IDs, bad files, deletion). A fix to it has to be copied to every plugin.
- Changing `Plugin::NAME` moves the presets folder; don't, or move the files.
- Keyboard input in the name prompt depends on the host passing keys to the plugin window, like any text field in the editor.
