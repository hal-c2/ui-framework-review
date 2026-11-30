# Ljós + Rust: the mail app (round 3)

SPEC.md's mail reader on Ljós, written the way a Rust team would write it with Ljós today.

- **The view is QML** in Ljós's dialect (`qml/`: `import Ljos.Ui/Core/Controls`, typed parameters, t`` strings). It is the `ljos` entry's views, with their logic moved out.
- **Everything else is Rust**: the store, search, threading, MIME, the sanitiser, the composer's rules, dates and sizes, saving. It is exposed to the view as the native types of an `Inbox` module and as list models.
- **Threads** (loading the store, fetching remote images) reach the UI only through the application's `UiHandle<Msg>` (`src/lib.rs`, `Msg`).
- **MAIL_STORE, MAIL_DRAFTS_DIR and MAIL_SAVE_DIR** are read from the environment by the program (`src/main.rs`, `src/store.rs` `env_dir`). There is no wrapper script and no arguments, so the `ljos` entry's G1 does not arise here.

No measurements yet; the next round measures all entries together.

## Versions and pin

- **Ljós:** hal-c2/ljos-ui at `cf0ded7e7f2ca3a3520d032d09d6953b31ce6f88` (2026-11-29), the commit round 3 measured. It is a git dependency of `ljos` (features `shell` only: no media, camera, collation or bundled fonts) and `ljos_i18n` (feature `po`), plus `ljos` with `build` for `build.rs`. MIT.
- **Lockfile:** `Cargo.lock` is resolved against the git dependencies as committed, and `cargo build --release --locked` builds from it. A git-ignored `.cargo/config.toml` patching `https://github.com/hal-c2/ljos-ui` to a local checkout of the same commit avoids the fetch, but it rewrites the lockfile's sources, so don't commit a lockfile made with one.
- **Mail:** the shared `mailstore` crate in `../cxx-qt/mailstore` (the CXX-Qt and Qt-bridge entries' crate, used unchanged): mail-parser 1.0.2, mail-builder 2.0.1, ammonia 4.2.5.
- **Rust:** rustc 1.98.1, edition 2024. Release profile: `opt-level = 3`, thin LTO, `codegen-units = 16`, `panic = "unwind"`, not stripped.
- **Third-party code in the app:** none beyond those crates. The icons are corpus/icons' paths, inlined in `src/icons.rs`.

## Build and run

```
cd ljos-rust
LJOS_TYPES=write cargo test --release --test types   # refreshes ljostypes.json when a native type changes
cargo build --release --bin inbox-ljos-rust
MAIL_STORE=../corpus/small MAIL_DRAFTS_DIR=… MAIL_SAVE_DIR=… target/release/inbox-ljos-rust [--headless]
```

The harness's entry (`harness/native/apps.json`) is the binary itself: `["env", "{target:ljos-rust}/release/inbox-ljos-rust"]`. The harness gives every runtime the three variables through `--app-env`.

The search check: `MAIL_STORE=<store> inbox-ljos-rust --search-check > log`, then `python3 ljos/check-search.py <small|large> log`. It prints one `SEARCHCASE {json}` line per case of `corpus/search-cases.json`, from the same `mailstore::Store::search` the window uses (`src/check.rs`). 28/28 on the small store and 28/28 on the large one.

Tests: `cargo test --release`.
- Unit tests: MIME parts as cards, the plain view's paragraphs, search against `corpus/search-cases.json`, threading, the list diff, the composer's rules, reply fields, saving without overwriting.
- `tests/app.rs`: the whole program with no window (`App::build`) on the small store. It opens, searches, archives, refuses a bad draft, writes two drafts to two files, and checks that the compiled bindings agree with the interpreter (`aot_stats().mismatches == 0`).
- `tests/types.rs`: `ljostypes.json` is the native types as they are now.

## How the QML is compiled

Ahead of time, into the program. Nothing is compiled when the app starts.

- `build.rs` calls `ljos::build::compile_dirs_with_types_to_rust(["qml"], "ljostypes.json", $OUT_DIR/qml.pack)`. It type-checks every file against the native types' dump, writes the IR to `qml.pack`, and compiles the bindings and handlers to Rust in `qml.rs`.
- `src/lib.rs` `app()` is `ljos::App::new("Inbox").register(register).source(include_qml!("qml.pack")).compiled(include_compiled!("qml.rs")).root("Main")`.
- The binary links no QML parser and no TypeScript checker. A QML error is a build error, with the file, line and column.
- `ljostypes.json` is generated (`LJOS_TYPES=write cargo test --test types`) and committed, because `build.rs` cannot run the crate it builds.

## The Rust/QML split

| Rust (`src/`) | QML (`qml/`) |
|---|---|
| `Store` (`store.rs`): the loaded store, the folder, the query, the selection, the open conversation's header, the composer's draft, the theme and language. Every change the view asks for is an invokable: `selectAt`, `open`, `archive`, `toggleStar`, `reply`, `saveDraft`, `loadImages`… | Layout, colours from `Theme`, focus, keys, animations (archive slide, composer fade, reduced motion) |
| The conversation list as a `QmlListModel` keyed by conversation id (`model.rs`), told only the rows that change, so an archive removes one row and the view animates it | `ListView { model: store }` with `required property` roles |
| `Records` (`records.rs`): small list models the store fills (the open message's attachment cards, its earlier messages) and `Paragraphs`, a creatable type that turns a plain text into quote-levelled paragraphs | `Repeater`s over them |
| Singletons `Mail`, `View`, `Compose`, `Icons` (`singletons.rs`): avatar colour and initials, dates, sizes, type labels, the composer's checks, icon paths | Calls in bindings |
| MIME, threading, search, sanitising (`mailstore`); remote images (`store.rs` `load_images`, a thread); drafts and saves (`mailstore::write_draft`, `save.rs`) | — |

The view holds no state the app depends on. `Store` is the one source; the QML reads its properties and calls its methods.

The view is written in the same idioms as `ljos/` after its round-4 rewrite (`ljos/NOTES.md`, "Idioms"): each key handler is one TC39 `match` over the event, with object patterns (`when { key: Key.Down }`), or-patterns (`Key.Return or Key.Enter`) and guards (`when { text: "u" } and if (chosen)`); single-key handlers test `event is { key: … }`; the folder names and the composer's messages are `match`es over their kinds. A rule the TS entry keeps in the view is a Rust invokable here: "reply now if it is open, else open and reply" is `Store.replyTo` (`store.rs`), not an `if` in `MessageList.qml`. Kinds that cross from Rust stay `string` in the view, since the checker types a native invokable's result as `unknown` (Gaps), so those `match`es keep a `default`.

## Stock means, need by need

| Need | How | Gap |
|---|---|---|
| Environment | `std::env::var_os` in the program | — |
| Directory listing, reading files | `std::fs` in `mailstore::Store::open`, on a thread; `Msg::Loaded` through `UiHandle` | — |
| MIME | mail-parser 1.0.2 (`mailstore`) | — |
| HTML | `Text { format: Text.RichText }` on a white sheet in a `Flickable`, as the `ljos` entry | G6, G13, G15 (the rich-text subset) |
| Sanitising | ammonia 4.2.5 (`mailstore::sanitize`) | — |
| cid: and previews | parts become `data:` URLs in Rust (`shown.rs` `render`, `cards`) | — |
| Remote images | fetched on a thread, handed back as `data:` URLs (`Msg::Images`) | G6 (rich text reads no http image) |
| Drafts | `mailstore::write_draft`; a new file each time, never one that exists | — |
| Saving attachments | `save.rs`: `create_new`, so a name that is taken becomes `name-2.ext` | — |
| List virtualisation | `ListView` over the native model, keyed | — |
| Japanese | `i18n/ja.po` (the `ljos` entry's), parsed by `ljos_i18n::po` and installed as the catalogue; `App.language`; dates in Rust per language | — |
| Theme, motion | `Colors.dark`, `App.hints.colorScheme`, `Motion.reduced` | — |

## MIME

DECISION: the entry uses the shared `mailstore` crate unchanged rather than its own parser. The comparison already has an own-code TS parser (the `ljos` entry); this entry is the Rust team's choice, which is the library the other Rust entries use.

| Case | Handled by | Verdict |
|---|---|---|
| Header fields, folded | mail-parser | yes |
| Encoded words (RFC 2047 B/Q) in subject, names, file names | mail-parser | yes |
| The corpus's charsets (UTF-8, ISO-8859-1, Shift_JIS, ISO-2022-JP…) | mail-parser `text()` | yes |
| multipart/alternative | `mailstore` (first text/plain and text/html leaves) | yes |
| multipart/related, `cid:` images | `mailstore::part_by_cid` → `data:` URL (`shown.rs` `render`) | yes |
| Attachments | `mailstore` (Content-Disposition or a file name) → `Records` cards (`shown.rs` `cards`) | yes |
| Nested message/rfc822 | walked into for its parts; its own header and body are not shown | partly |
| A missing Content-Type | read as text/plain | yes |
| format=flowed | lines shown as sent (`format.rs` `paragraphs`); no reflow | no |

## Sanitiser

The shared `mailstore::sanitize`, ammonia 4.2.5 with an explicit tag and attribute list. See `../cxx-qt/NOTES.md` "Sanitiser" for the table: forms lose their tags and keep their text, iframes, objects, scripts and `<style>` go with their content, `on*` attributes go, URL schemes are http, https, mailto and cid only, relative URLs are denied. Until "Load images", each remote `<img>` is a box of its declared size (`format::box_url`) and is counted.

## What was hard

- **Native method results are untyped in the view.** At the pin, the checker types a call to a native type's invokable as `unknown`, although `ljostypes.json` records its return type (`crates/ljos/src/oracle.rs` `method_returns` answers `None` for native types). A typed property bound to such a call is refused, and so is `String(…)` over it ("`value` is a boolean or a number or a string; this gives it an unknown value"); `as` is refused by design (`ts-no-cast`).
  - DECISION: the view turns a native string result into a string with a template literal, `` `${View.rowDate(row.date, row.store.lang)}` ``, which the checker accepts. It is the one conversion used, at the boundary.
  - DECISION: values the view uses as structured data are never method results. They are properties (`shownSubject`, `draftTo`…) or list-model roles read through `required property` (attachment cards, earlier messages, paragraphs). That is how a Rust model reaches QML in any case, and it keeps every member read typed.
- **No member reads on untyped values.** A first version handed the view records (`store.shown.subject`); the checker refuses that. The header became flat properties and the lists became `Records` list models.
- **Invokable signatures.** `#[qml(invokable)]` must spell its return as `Result<T, EngineError>`; a type alias of it does not satisfy the macro.
- **The ljos MCP server** (the authoring tools the repository's `.mcp.json` starts) failed to connect (CONNECT_TIMEOUT after 30 s) in this session, so type and binding questions were answered from `docs/DIALECT.md` and the checker's messages at build time.

## Missing from SPEC, plainly

- `<style>` blocks are dropped by the sanitiser, so class-based styling is lost; rich text ignores padding, borders and widths (the newsletter does not look like the newsletter).
- format=flowed is not reflowed.
- Archive and read/star marks are kept in memory, as SPEC §1 allows.
- Accessibility was not walked over AT-SPI.

## Gaps (Ljós, at the pin)

- Native invokables' return types are unknown to the checker (above).
- `String(x)` on an `unknown` is refused; a template literal is accepted. The two disagree.

## DECISIONs

- DECISION: only the view is QML. No `.ts` files: every rule the `ljos` entry has in `logic/*.ts` is Rust here.
- DECISION: the shared `mailstore` crate is used unchanged (MIME, search, threading, sanitiser, drafts).
- DECISION: native string results pass to typed properties through template literals; structured values are properties or list-model roles (What was hard).
- DECISION: `ja.po` is the `ljos` entry's catalogue, copied, so both entries say the same thing in Japanese.
- DECISION: without a `UiHandle` (a test), the store loads on the UI thread, so `App::build` tests see a loaded store.
- DECISION: a refused draft keeps the composer open, so nothing typed is lost.
- DECISION: `src/check.rs`, `build.rs`, tests, the Cargo files, `ljostypes.json` (generated) and `i18n/ja.po` are not counted in `code.json`, as the `ljos` entry does not count `check.ts` or `ja.po`. The shared `mailstore` source is counted, as qt-bridge counts it.
