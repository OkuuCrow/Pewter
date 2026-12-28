# Why this copy exists

Source: https://github.com/wash2/accesskit, commit aa3b163, folder platforms/unix.
This is the AccessKit copy that the pinned COSMIC fork of iced depends on.

The one change is in src/context.rs: it watches `org.a11y.Status.IsEnabled`
instead of `ScreenReaderEnabled`. at-spi2-core 2.62 (Fedora 45) only offers
`IsEnabled`, so without the change no screen reader can see any Pewter window.

Delete this folder when the fork moves to an AccessKit that watches IsEnabled.
See docs/decisions/0001-toolkit.md.
