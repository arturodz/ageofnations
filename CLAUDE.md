# Age of Nations

A real-time strategy game in Rust: `sim` (rules, integers only, same on every machine), `net`, `server`, `client`, `spritegen`.

- Building, testing, hosting: `README.md`. Adding units, buildings, civilizations, maps, balance: `docs/EXPANDING.md`. Art: `art/LOOK.md`.
- `cargo test --release` before committing. Use a fresh ratings file for every run of the server by hand.
- Any change in `crates/sim` or the messages raises `VERSION` in `crates/net/src/lib.rs` once per release.
- The computer player scores; it gets no rules for single units, civilizations or maps, and knows only what it has seen.
- A change that players notice gets a line in `CHANGELOG.md` under the next version; that section becomes the release notes.
