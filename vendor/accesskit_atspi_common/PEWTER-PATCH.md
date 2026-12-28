# Why this copy exists

Source: https://github.com/wash2/accesskit, commit aa3b163, folder
platforms/atspi-common.

One fix, in src/node.rs (search for "Pewter patch"): a screen reader was told
that a disabled button is enabled. The adapter only looked at "disabled" for
kinds of control that can also be read-only, and a button cannot.

Delete this folder when upstream reports disabled for every control.
