---
status: accepted (built)
---

# Simple and advanced views

The window has two views, picked with SIMPLE and ADVANCED at the top. It follows the compressor's design (open-compressor ADR 0012), the reference for the plugin family.

- **Simple** (the default) shows the mode and the preset menu in the header, then one row of knobs: Pre-delay with its MS/SYNC switch, Size, Decay, Damping, Freeze, Low cut, High cut and Mix. These shape a reverb in most mixes: which space, how big, how long, how dark, where it sits in the spectrum and how much of it.
- **Advanced** adds Diffusion, Early/late, the modulation's Rate and Depth, Duck, Width and Output. These refine a mode's own character, which each mode and preset already sets to suit it, or solve a particular mixing problem (ducking, width).

The low and high cut stay in the simple view: cleaning up the reverb's low end and darkening it are among the first things done to a reverb in a mix. Freeze stays because it's a single switch and one of the plugin's main features.

The view only changes what's drawn. Every parameter stays the same in both views: hidden ones keep their values, keep shaping the sound, and stay automatable. Switching views never changes the audio. No parameter ID changes.

The window keeps its size and the bottom row its height in both views, so the decay display doesn't move. The simple view spreads its four sections (Space, Decay, Tone, Output) over the full width and uses the last line of the row for a note about the hidden controls. When one of them is away from its default, the note says so in orange ("Also set in Advanced: Modulation, Duck"); otherwise it quietly lists what the advanced view adds. Clicking the note opens the advanced view. `ReverbParams::hidden_changes` decides what counts; the modulation rate and depth count together as "Modulation".

Every factory preset sets some advanced controls (diffusion, early/late, modulation, ducking or width), so after picking one the simple view names them. That's intended: the preset is shaping the sound with them.

The view is saved with the session in a `#[persist = "advanced_view"]` field, not a parameter, so hosts don't list it among the automatable parameters.

## Considered Options

- **Diffusion or early/late in the simple view:** they change the character of a mode, which the mode and presets already set; most users pick a different mode instead.
- **Output in the simple view:** a reverb rarely needs gain after the mix, and the host's fader does the same job.
- **A collapsible panel that grows the window:** hosts handle a plugin resizing itself unevenly, and the window size is the user's choice.
- **Reset the hidden controls when switching to simple:** switching views would change the sound, and switching back would lose settings.
- **A parameter for the view:** it would show up in the host's automation list, and automating a view makes no sense.

## Consequences

- `advanced_view` is a saved identity like the parameter IDs: renaming it resets every saved session to the simple view.
- Sessions saved before this change open in the simple view; the note names any hidden controls they changed.
- A new control has to be put in one view or the other. If it goes in the advanced view only, add it to `hidden_changes`.
- `simple_view_flags_hidden_controls_that_shape_the_sound` and `the_view_is_saved_with_the_session` cover the note and the saving. How the views look still needs checking in a host or the standalone.
