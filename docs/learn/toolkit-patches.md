# Why there is copied code in vendor/

Pewter's buttons and text come from a library called iced. Parts of it had
bugs, mostly ones that stop screen readers from working, so we keep our own
fixed copies.

- A **screen reader** does not look at pixels. Each app sends it a tree: "this
  window has a button named Open menu". This is called the accessibility tree.
- The **event loop** is the part of an app that sleeps until something happens,
  such as a mouse click. If another thread leaves a message for it, that thread
  must also wake it up, or the message just waits.

One more fix is about the mouse. While a program is busy, clicks and movements
wait in a queue. iced gave every waiting event the mouse's newest position, so a
click could land somewhere the mouse only went afterwards. Our copy handles the
queue in pieces, each with the position that belongs to it
(`vendor/iced_winit/src/pewter_batch.rs`).

`vendor/changes.patch` shows every line we changed. Cargo is told to use our
copies by the `[patch]` sections in `Cargo.toml`.

More reading: https://accesskit.dev and
https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html
