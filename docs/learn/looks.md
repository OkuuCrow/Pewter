# Look files

A look is one TOML file (a simple "name = value" format) with every color and a
few shape choices. The four built-in ones are in `data/looks/`.
`crates/pewter-theme/src/look.rs` reads them.

A mistake in a file gives a message with the line number. A file with a higher
`version` than this Pewter understands is refused.

More reading: https://toml.io
