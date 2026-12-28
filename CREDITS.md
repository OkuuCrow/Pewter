# Credits

## Fonts (SIL Open Font License 1.1, see data/fonts/OFL-*.txt)

- Signika, by Anna Giedryś
- PT Sans Caption and PT Mono, by ParaType
- Jersey 15, by Sarah Cadigan-Fried

Source: https://github.com/google/fonts

## Code

Patched copies of two libraries are in `vendor/`. Each has a `PEWTER-PATCH.md`
saying what was changed, and keeps its original license.

- `vendor/iced_winit`, from https://github.com/pop-os/iced (MIT)
- `vendor/accesskit_atspi_common`, from https://github.com/wash2/accesskit (MIT
  or Apache-2.0; parts under the Chromium license)
- `vendor/accesskit_unix`, from https://github.com/wash2/accesskit (MIT or
  Apache-2.0)

The drag and drop widget in `spikes/toolkit/src/drag.rs` follows the approach
used by libcosmic (https://github.com/pop-os/libcosmic, MPL-2.0).
