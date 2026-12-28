# Why there is copied code in vendor/

Pewter's buttons and text come from a library called iced. Two parts of it had
bugs that stop screen readers from working, so we keep our own fixed copies.

- A **screen reader** does not look at pixels. Each app sends it a tree: "this
  window has a button named Open menu". This is called the accessibility tree.
- The **event loop** is the part of an app that sleeps until something happens,
  such as a mouse click. If another thread leaves a message for it, that thread
  must also wake it up, or the message just waits.

`vendor/changes.patch` shows every line we changed. Cargo is told to use our
copies by the `[patch]` sections in `Cargo.toml`.

More reading: https://accesskit.dev and
https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html
