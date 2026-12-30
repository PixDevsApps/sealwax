# Build

Synced: 2026-10-09

## Toolchain and system libraries

| Item | Version on the development machine (2026-10-04) |
| --- | --- |
| Rust (rustup, stable) | 1.98.1; MSRV 1.92 (`rustup toolchain install 1.92`: `tools/ci.sh` checks it) |
| GTK 4 | 4.22.4 |
| libadwaita | 1.9.3 |
| WebKitGTK 6.0 | 2.52.6 |
| SQLite | 3.53.4 |
| GLib / GIO | 2.88.3 |
| libsecret | 0.21.7 (gnome-keyring 50 provides the Secret Service) |
| cargo-deny | 0.20.2 (`cargo install --locked cargo-deny`; `tools/ci.sh` runs it offline, `deny.toml`) |

Arch packages needed to build: `gtk4`, `libadwaita`, `webkitgtk-6.0`, `sqlite`, `pkgconf`, `rust` (or rustup). Optional at runtime: `gnome-keyring` (or another Secret Service provider), `hunspell` with a hunspell dictionary (such as `hunspell-en_us`) for spell check: a dictionary alone isn't enough.

Not installed here (no action needed for M0): mold/lld, rust-analyzer, blueprint-compiler, meson.

## Commands

```bash
cargo build                       # the app (default member)
cargo build --workspace           # every crate
cargo test --workspace
bash tools/ci.sh                  # fmt, clippy -D warnings, the MSRV check, rustdoc -D warnings, cargo deny, tests, build
SEALWAX_CI_DISPLAY=19 bash tools/ci.sh --ui   # plus a headless smoke run, the self-test scripts and the hostile suite
bash tools/ci.sh --testbed        # plus every testbed suite (see Mail testbed)
tools/headless.sh 19 target/debug/sealwax-selftest --self-test tests/selftest/window.sealwax-test
cargo run -p sealwax -- --version
```

`tools/ci.sh` and `tools/restore-restart.sh` find the binaries in Cargo's target folder, so a worktree can build into one of its own with `CARGO_TARGET_DIR`; the MSRV check uses `msrv/` inside it.

## Workspace

| Crate | Path | Role |
| --- | --- | --- |
| `sealwax-domain` | `domain/` | Pure mail logic: no I/O, no GTK, no threads |
| `sealwax-ui-model` | `ui-model/` | The pure UI model on top of it: the action registry, the keymap and `keys.toml`, the palette's matcher, the theme and its stylesheets, the window layout, the search field's suggestions (ADR-003 amendment of 2026-11-04), and the translation catalogs (`ui-model/i18n/<tag>.ftl`, built into the binary, ADR-033) |
| `sealwax-infrastructure` | `infrastructure/` | Local std I/O, logging; the store's suites are one test binary, `tests/store/`, with the `test-support` feature (the schema steps and internals they check, the loopback lookup) |
| `sealwax-engine` | `engine/` | tokio: network, sync, op queue, secrets |
| `sealwax` | `app/` | GTK app, binary `sealwax` (as released: no self-test code) |
| `sealwax-uitest` | `uitest/` | `sealwax-selftest`, Sealwax with the app's `test-hooks` feature (the self-test runner, the sample mail, the stand-in composer backend), and the harnesses in `uitest/examples/` (hostile, reader_*, composer_live, notify_live, palette, theme_*); never packaged (ADR-025 amendment). Not a default member: `cargo build -p sealwax-uitest` |
| `sealwax-fixtures` | `devtools/fixtures/` | Synthetic `.eml` corpora, import and store benchmarks, `bench-conversation` (workspace glob `devtools/*`, `publish = false`) |
| `sealwax-dns-canary` | `devtools/dns-canary/` | A preloadable `getaddrinfo` that records and refuses every name looked up, for the hostile suite (M5) |
| `email-spike-s1` … `email-spike-s7` | `archive/spikes/<id>-<topic>/` | M0 measurement code, one crate per spike: a workspace of its own with its own `Cargo.lock`, excluded from this one and not built by `tools/ci.sh` ([archive/spikes/README.md](../archive/spikes/README.md), ADR-025) |
| `sealwax-fuzz` | `fuzz/` | libFuzzer targets (M9, ML-093); a workspace of its own, excluded from this one, built by `tools/fuzz.sh` |
| `imap-proto` (patched) | `vendor/imap-proto/` | imap-proto 0.17.0 with upstream's nesting limit for BODYSTRUCTURE and body extensions and Sealwax's three changes for Proton Mail Bridge's replies (ADR-006 amendment of 2026-11-03), used through `[patch.crates-io]` here and in `fuzz/`; excluded from the workspace ([vendor/README.md](../vendor/README.md), ADR-006 amendment of 2026-10-25) |
| `async-imap` (patched) | `vendor/async-imap/` | async-imap 0.12.0 whose buffer grows with a literal's data instead of to its announced size at once and whose IDLE can be refused without a panic, used through `[patch.crates-io]` here and in `fuzz/`; excluded from the workspace ([vendor/README.md](../vendor/README.md), ADR-006 amendments of 2026-10-27) |

Dev and test profiles: `debug = "line-tables-only"` for workspace crates and `debug = false` for dependencies, keeping panic backtraces with file and line numbers while cutting debug binary sizes and linker memory (override with `CARGO_PROFILE_DEV_DEBUG=2` for full workspace DWARF in a debugger). Release profile: thin LTO, one codegen unit. The M0 spike crates keep their `email-spike-*` names (ADR-010).

## Fixture data

```bash
cargo build --release -p sealwax-fixtures
target/release/sealwax-fixtures generate --count 2000 --seed 7 --out target/m1-store/eml
target/release/sealwax-fixtures import --count 100000 --seed 1 --store target/m1-store/100k/store.sqlite
target/release/sealwax-fixtures bench --store target/m1-store/100k/store.sqlite
target/release/sealwax-fixtures check --store target/m1-store/100k/store.sqlite
target/release/sealwax-fixtures bench-search --store COPY/store.sqlite --blobs COPY/blobs --cold 10 --warm 30 --rebuild yes
target/release/sealwax-fixtures export-backup --root DIR --out FILE   # the store at DIR/data/sealwax/store.sqlite
```

`bench-search` (M7) times the first 50 results of 38 query shapes cold and warm, a word typed a key at a time, the index's size, schema v10's pass when the store comes from an earlier build, Rebuild Search Index with flag changes and searches beside it, and optionally (`--date-keyed yes`) S3's date-keyed table to compare; run it on a copy, since it migrates and rebuilds.

`export-backup` (ADR-036) times a backup of a fictional store and reads it back; `--cancel-after MS` times a cancel instead. `restore-backup` rebuilds one in the profile's private folder as a restore does, times it and removes it again; `--place now` moves it into the place of an empty profile, and `--place start` leaves that to the next start of Sealwax.

Always give `--store` a scratch path; the app's own store is `SealwaxDirs::from_env().store_file()`. The store links the system SQLite and refuses one older than 3.45.3 (the oldest rusqlite 0.43 builds against) or without FTS5 and `contentless_delete`.

## Reader measurements (M5)

```bash
python3 tools/corpus/fetch.py                  # the real-world corpus into .local/corpus/real/ (open-licensed templates, checked by SHA-256)
cargo build --release -p sealwax-uitest --example reader_corpus --example reader_memory
SEALWAX_OMARCHY_STATE=$PWD/.local/reader-examples/corpus-theme SEALWAX_HEADLESS_TIMEOUT=900 \
    tools/headless.sh 33 target/release/examples/reader_corpus [--previews]
SEALWAX_HEADLESS_TIMEOUT=600 tools/headless.sh 31 target/release/examples/reader_memory
```

The fetch makes anonymous HTTPS GETs of public files with a generic User-Agent; the templates stay out of the repository (`tests/corpus/real/SOURCES.toml` lists them with their licences). Both harnesses write only under `.local/`. On the live session they run only under a live-window authorization (`reader_memory --live`), and measure at the window size the compositor gives.

## Composer measurements (M6)

```sh
tools/kill9-compose.sh 46 10        # kill -9 while composing: seconds of typing lost per run (bar 5 s)
cargo build --release -p sealwax-uitest --example composer_live
tools/headless.sh 45 target/release/examples/composer_live          # dry run (Broadway)
target/release/examples/composer_live --live                        # authorized live runs only
```

`keyring-restart.sh` (run by `tools/ci.sh --ui`; needs `gnome-keyring`) restarts a gnome-keyring-daemon of its own under the engine's secret store, on a private bus with a scratch home. `restore-restart.sh <display>` (debug build first: `cargo build -p sealwax-uitest`; run by `tools/ci.sh --ui`) restores a backup of a fictional profile in the app and lets Sealwax really restart, which the self-tests leave out, then checks what the user has (ADR-036); its logs stay in `.local/restore-restart/`.

`kill9-compose.sh` (debug build first: `cargo build -p sealwax-uitest`) runs Sealwax headless on a scratch store under `.local/kill9/`, types into a composer every 200 ms, kills it with SIGKILL at a random moment, starts it again on the same folders and reads the reopened draft; about 12 s a run, so it isn't in `tools/ci.sh`. `composer_live` times an edit to the painted frame in the real composer's editor (S7's method: WebKit's `InsertText`, a paint probe, no key events) in a small document and above a 199 KB quoted thread, then scrolls the quote; it makes no input, uses scratch XDG folders, writes its report under `.local/reader/`, and ends by itself. The testbed's sending suites (`send_testbed`, `append_testbed`, `outbox_testbed`) run under `tools/ci.sh --testbed`; `SEALWAX_OUTBOX_SEEDS` sets the outbox suite's seeds (2 by default).

## Search, notification and background measurements (M7)

```sh
cargo build --release -p sealwax-uitest
SEALWAX_HEADLESS_TIMEOUT=900 tools/headless.sh 53 target/release/sealwax-selftest --self-test tests/selftest/perf-search.sealwax-test   # key → results at 100,000
python3 tools/testbed/notify_e2e.py 21          # new mail in background mode, end to end on the testbed (cargo build -p sealwax-uitest first)
cargo build -p sealwax-uitest --example notify_live
tools/headless.sh 56 target/debug/examples/notify_live            # dry run (the stand-in clicks)
target/debug/examples/notify_live --live                          # authorized live runs only: the user clicks
```

`perf-search` uses perf-list's 100,000-message fixture store under `target/perf-list/`. `notify_e2e.py` runs `tests/selftest/testbed-notify.sealwax-test` (the real engine on Stalwart's `newmail` user, the window closed into background mode) and APPENDs one fictional message as another IMAP client once the window has closed, timing its OK to the notification at the stand-in server. `notify_live` sends two notifications over a scratch fictional mailbox (app-id `io.github.pixdevsapps.Sealwax.NotifyLive`) and records which message each click opened; it injects no input. `SEALWAX_CLOSE_WINDOW_AFTER_MS` (development builds only) closes the first main window that long after its first frame, a test hook like `SEALWAX_EXIT_AFTER_MS` (`background-*` self-tests).

## POP3 suites (M8)

```sh
SEALWAX_TESTBED_CA=$PWD/tools/testbed/certs/ca.pem cargo test -p sealwax-engine --release --test pop3_testbed -- --ignored --test-threads=1
SEALWAX_TESTBED_CA=$PWD/tools/testbed/certs/ca.pem cargo test -p sealwax-engine --release --test pop3_accounts_testbed -- --ignored --test-threads=1
tools/headless.sh 21 target/debug/sealwax-selftest --self-test tests/selftest/testbed-pop3-setup.sealwax-test
```

`pop3_testbed` (the client: Dovecot's and Stalwart's POP3 over both securities, alice read-only, `popclient`'s own INBOX for deletions, cuts through the fault proxy; `SEALWAX_POP3_SEEDS` sets its fault runs, 5 by default) and `pop3_accounts_testbed` (an account's actor end to end on `popclient`) also run under `tools/ci.sh --testbed`. `testbed-pop3-setup` adds a POP3 account through the assistant on Stalwart's POP3 (port 16995): never point it at Dovecot's alice, since Dovecot marks downloaded mail read when the POP3 session ends. `engine/tests/pop3.rs` (a scripted server), `pop3_log.rs` and `pop3_accounts.rs` (a fake maildrop) run in CI.

## Fuzzing and the advisory check (M9)

```sh
bash tools/fuzz.sh list                    # the 14 targets
bash tools/fuzz.sh message 900             # build, then fuzz one target for 900 s
bash tools/fuzz.sh all 600 4               # every target, 600 s each, 4 at a time
bash tools/fuzz.sh repro html target/fuzz-artifacts/html/crash-…   # one input again
SEALWAX_CORPUS_REAL=/path/to/.local/corpus/real bash tools/fuzz.sh html 900   # from a worktree
git clone --depth 1 https://github.com/rustsec/advisory-db target/advisory-db
python3 tools/advisories.py -v target/advisory-db Cargo.lock
```

The fuzz targets live in `fuzz/`, a workspace of its own (excluded from the main one), so `cargo build` and CI never compile them. They link libFuzzer through the `libfuzzer-sys` crate on the stable toolchain, instrumented with SanitizerCoverage flags (`-C passes=sancov-module`); no nightly, no `cargo-fuzz` and no AddressSanitizer. Debug assertions and overflow checks are on (`fuzz/Cargo.toml`). Each target calls an entry point in the crates (`sealwax_domain::fuzz`, `sealwax_ui_model::fuzz`, `sealwax_infrastructure::fuzz`, `sealwax_engine::fuzz`, built for tests and with the `fuzz` feature) that also checks what the parser promises, so a property that fails is a crash. Working corpora, crashes and logs go to `target/fuzz-corpus/`, `target/fuzz-artifacts/` and `target/fuzz-logs/`; the checked-in seeds and every crash found are in `fuzz/corpus/<target>/`, which `cargo test -p sealwax-domain -p sealwax-ui-model -p sealwax-infrastructure -p sealwax-engine` runs through the same entry points. The advisory check reads the public RustSec database (cloned into `target/`, never committed) instead of installing `cargo audit`.

## Headless GTK runs

`tools/headless.sh <display> <cmd...>` starts `gtk4-broadwayd` (from GTK 4.24, GTK's daemon patched by `tools/broadwayd/build.sh`, which needs a C compiler, `pkg-config`, `patch`, `curl` and Python, and downloads GTK's release tarball once; see TESTING.md) on `127.0.0.1:<8080 + display>`, runs the command with `GDK_BACKEND=broadway`, a private D-Bus bus from `tools/headless-dbus.conf` (no service directories, so no portal, gvfs or at-spi can start and reach the live session), `GSETTINGS_BACKEND=memory` and `ADW_DISABLE_PORTAL=1`, and cleans up the daemon and its socket. It refuses a display that is already in use. Every run gets scratch XDG folders under `.local/headless-<display>/` (config, cache, data, state), so nothing it writes — WebKit's data included — lands in the user's home. Never replace it with a plain `dbus-run-session`.

## Mail testbed

`tools/testbed/` (ML-005) is the Docker Compose project `mail-testbed`. Every port is bound to 127.0.0.1 and all data is synthetic. Docker use is authorized for the testbed only.

| Service | Image | Ports |
| --- | --- | --- |
| Dovecot, full extensions | `dovecot/dovecot:2.4.5` | 14993 IMAPS, 14143 IMAP+STARTTLS, 14995 POP3S, 14110 POP3+STLS (M8) |
| Dovecot, IMAP4rev1 only | `dovecot/dovecot:2.4.5` | 15993, 15143 |
| Stalwart | `stalwartlabs/stalwart:v0.16.24` | 16993, 16143, POP3S 16995, POP3+STLS 16110 (M8), SMTP 16025, submission 16587, submissions 16465, HTTP/JMAP 16080 |
| Mailpit | `axllent/mailpit:v1.31.4` | SMTP 17025 (STARTTLS), API 17080 |

```bash
tools/testbed/up.sh                 # start (generates the testbed CA on first use)
tools/testbed/seed.sh               # users, folders and 10k messages; about 3 min the first time
python3 tools/testbed/check.py      # health check
tools/testbed/down.sh               # stop and remove; --keep-volumes keeps the mail
```

The users are alice, bob, perf, rand, fault, idle, spike, ops, opsfault and triage (the last three added for M4), carol, dave, outbox and outboxfault (added for M6's sending suites) newmail (M7's new-mail suite and end-to-end check) and popclient (M8's POP3 client and accounts suites; on a running testbed, `python3 tools/testbed/stalwart_setup.py` and `tools/testbed/seed.sh` add them), password `testbed-password`. Clients trust the generated CA `tools/testbed/certs/ca.pem` explicitly (the S1 harness takes an override path from `MAIL_TESTBED_CA`), never through the system store or a disabled verifier. The scripts need Python 3 (standard library only), OpenSSL and Docker Compose.

`bash tools/ci.sh --testbed` (M3) runs, after the usual checks, every test file with tests ignored as "needs the testbed", in release and one test at a time, since the suites share test users; each file's output goes to `.local/testbed-<package>-<file>.log`. With no testbed container running it starts and seeds the testbed first and stops it at the end with `down.sh --keep-volumes`; a running testbed is used and left running, and a partly running one is refused. The suites need `tools/testbed/certs/` (the CA, and the server certificate for their proxies); a worktree has none. With the testbed running, link it there from the checkout that started it; to start the testbed from the worktree itself, copy the main checkout's folder there first, because `up.sh` otherwise makes a new CA, which a kept Stalwart volume doesn't know. The sync soak (ML-049) is ignored for another reason and stays out; it runs by hand for as long as `SEALWAX_SOAK_MINUTES` says (30 unless set):

```bash
SEALWAX_TESTBED_CA=$PWD/tools/testbed/certs/ca.pem SEALWAX_SOAK_MINUTES=1440 SEALWAX_SOAK_CHECK_MINUTES=60 \
  cargo test -p sealwax-engine --release --test soak -- --ignored --nocapture
```

## Accounts in development builds

Development builds (`cfg!(debug_assertions)`, the `.Devel` app-id) keep their own folders, `sealwax-devel` in each XDG base directory where the installed Sealwax has `sealwax` (since 2026-10-26, [ADR-010 amendment](DECISIONS.md#adr-010-amendment--development-builds-keep-their-own-folders-2026-10-26)), so they start with no accounts and never open the installed app's store. The engine's live examples (`send_live`, `oauth_live`) still read the installed Sealwax's `config.toml`.

They read two overrides that release builds ignore ([SECURITY.md](SECURITY.md#credentials)):

- `SEALWAX_TEST_CA=<file>` trusts exactly that CA instead of the system's (the testbed's `tools/testbed/certs/ca.pem`);
- `SEALWAX_SECRETS=memory` keeps passwords and tokens out of the keyring.

The testbed end to end through the real engine and the setup assistant (not in CI; start and seed the testbed first, and stop it after):

```bash
tools/headless.sh 33 target/debug/sealwax-selftest --self-test tests/selftest/testbed-setup.sealwax-test
bash tools/ci.sh --testbed
```

Triage end to end (M4): prepare the user `triage` (every folder emptied, eight synthetic messages in its INBOX), run the script, then print what the servers hold:

```bash
SEALWAX_TESTBED_CA=$PWD/tools/testbed/certs/ca.pem python3 tools/testbed/triage_mailbox.py fill dovecot stalwart
tools/headless.sh 25 target/debug/sealwax-selftest --self-test tests/selftest/testbed-triage.sealwax-test
SEALWAX_TESTBED_CA=$PWD/tools/testbed/certs/ca.pem python3 tools/testbed/triage_mailbox.py show dovecot stalwart
```

`tools/ci.sh --testbed` runs every engine testbed suite, M4's `write_testbed` (the IMAP writes and S1's lost replies) and `ops_testbed` (the op runner: crash replay, the undo window, the randomized triage suite) included.

**Sign in with Microsoft** needs the client ID in `config.toml` or at build time ([OAUTH-SETUP.md](OAUTH-SETUP.md#where-the-id-goes)); packages made with `tools/package-source.py` build it in (2026-10-09). Two runners check it against a real account, which needs the owner's authorization each time: `spikes/s5-oauth` (S5) and `cargo run -p sealwax-engine --example oauth_live -- <address> [--resign-in]` (ML-032), which uses scratch folders and a test app-id in the keyring and removes everything at the end. `RUST_LOG=info,sealwax_engine::smtp=debug cargo run -p sealwax-engine --example send_live -- <address>` (2026-10-13) sends through a Microsoft 365 account with the patched lettre: one message from the account to itself, and one whose From the mailbox doesn't own, which Microsoft refuses with a long SendAsDenied reply (issue #2); it keeps the tokens in memory only, and each run needs the owner's authorization. The user signs in in the browser, so tell them before starting a run.

## Packaging

`packaging/` contains:
- `PKGBUILD.in`, the package built from source (`sealwax`);
- `aur/sealwax-bin/PKGBUILD.in`, an AUR package that installs a release's prebuilt files (ADR-021; never published, and not planned since 2026-10-18);
- the desktop file `io.github.pixdevsapps.Sealwax.desktop` (`DBusActivatable=true`, `MimeType=x-scheme-handler/mailto;`, `Exec=sealwax %u`);
- the D-Bus service file (`sealwax --gapplication-service`);
- the AppStream metainfo `io.github.pixdevsapps.Sealwax.metainfo.xml` (what software centres show: summary, description, screenshots from `docs/images/screenshots/` at a tag, branding colours, releases), installed by both packages; `appstreamcli validate --no-net` must pass;
- `flatpak/`, the Flatpak ([ADR-027](DECISIONS.md#adr-027--a-flatpak-from-sealwaxs-own-repository-2026-11-11)): the release manifest `io.github.pixdevsapps.Sealwax.yml` (GNOME 51, the release profile), a `.Devel` one (the debug build under the development app-id, to run beside an installed Sealwax), and `cargo-sources.json`, the crates for the build that has no network, written from `Cargo.lock` by `python3 tools/flatpak-cargo-sources.py` (after every `Cargo.lock` change; `--check` says whether it's current). A local build: `flatpak-builder --force-clean --state-dir=.local/flatpak/state .local/flatpak/build-devel packaging/flatpak/io.github.pixdevsapps.Sealwax.Devel.yml` (needs `flatpak-builder` and, per user, `org.gnome.Sdk//51`, `org.gnome.Platform//51` and `org.freedesktop.Sdk.Extension.rust-stable//26.08` from Flathub);
- the icon under `packaging/icons/hicolor/`: PNGs from 16 to 512 px of the wax seal in `packaging/icons/source/sealwax-seal.png` (2026-10-08; the envelope tile's SVGs before). `python3 tools/make-icons.py packaging/icons` regenerates them with ImageMagick (`magick`), sharpening the sizes up to 64 px and drawing 16 and 24 px with the rings smoothed and a bold @ in Noto Sans Bold (2026-10-21, the 1.0 icon check), and the scalable SVG that carries the 512 px PNG;
- `licenses/`, the standard MIT and Apache-2.0 texts for crates whose source has no license file: `MIT.txt` is unarray 0.1.4's `LICENSE-MIT` and `Apache-2.0.txt` is autocfg 1.5.0's `LICENSE-APACHE`, copied unchanged.

**Third-party licenses** (the owner's decision D17, 2026-10-21): the package carries `/usr/share/licenses/sealwax/THIRD-PARTY-LICENSES.txt` beside the MIT `LICENSE`, with the licenses of every crate the binary is built from. `python3 tools/licenses.py` makes it (Python's standard library and Cargo only), by default into `target/THIRD-PARTY-LICENSES.txt`; `--output PATH` writes it elsewhere, `--manifest-path` reads another checkout and `--offline` stops Cargo downloading missing crates. The crates are those `cargo tree -p sealwax -e normal,build --target x86_64-unknown-linux-gnu` lists: normal and build dependencies with the binary's own features, so dev-dependencies, the spikes, devtools and fuzz stay out, and so do the 29 crates that `cargo metadata`'s graph alone would add because other workspace members turn on features the binary doesn't use (aws-lc-rs, in the binary since ADR-034, and quinn among them, 2026-10-21). A package built on aarch64 carries the same x86_64 list: aarch64's crates are that list without `core_detect` and `cpufeatures`, so none goes unlisted (2026-11-09). Sealwax's own crates are left out; the vendored lettre is in, marked as part of Sealwax's source. From each crate's folder (`cargo metadata`) the file takes every `LICENSE*`, `LICENCE*`, `COPYING*`, `COPYRIGHT*`, `NOTICE*` and `UNLICENSE*` file and `LICENSES/`, line endings made `\n`, and prints a text that several crates ship byte for byte once, with the crates and file names it belongs to; MIT and BSD texts carry their copyright lines, so each crate's own file is kept. A crate with no license file gets `packaging/licenses/`'s text for each licence in its expression, headed with the authors from its `Cargo.toml` (names only); the script prints those crates, and stops when a licence has no text there (add it, copied from another crate's file). It also prints the crates whose expression names a copyleft licence or none. The output is sorted and holds no date, version or path of the machine, so it changes only when the dependencies do. `python3 tools/test_licenses.py` (run by `tools/ci.sh`) checks the walk on a small offline workspace.

On 2026-10-21 (Cargo.lock of 0.5.1): 307 crates, 659,444 bytes, 191 texts. Standard texts for javascriptcore6 0.6.0, javascriptcore6-sys 0.6.0, webkit6 0.6.1 and webkit6-sys 0.6.0 (MIT) and stop-token 0.7.0 (MIT OR Apache-2.0). Copyleft named: cssparser 0.37.0 and dtoa-short 0.3.5 (MPL-2.0, through ammonia; their source is on crates.io, as the file says) and self_cell 1.3.0 (Apache-2.0 OR GPL-2.0-only, through async-imap; the OR leaves Apache-2.0 open). Regenerated with `python3 tools/licenses.py`; nothing to commit, as the file is made into `target/` or `.local/package/`.

`python3 tools/package-source.py` writes a deterministic tarball of HEAD, its `THIRD-PARTY-LICENSES.txt` (the tarball's own `tools/licenses.py` run on its own tree, so it matches HEAD's `Cargo.lock`) and a filled-in PKGBUILD to `.local/package/` (version, both files' SHA-256, `SOURCE_DATE_EPOCH` from the commit); the PKGBUILD takes the license file as a second source and installs it. Building it (`cd .local/package && makepkg --cleanbuild --force`) is authorized for M1 as a build without install; installing needs its own authorization. Where Rust comes from rustup (as on the development machine, in `~/.cargo`), pacman can't see `rust` and `cargo`, so add `--nodeps`, as Stet does; pacman checks the runtime dependencies again at install time. The PKGBUILD turns off makepkg's `lto` option: with Arch's default `OPTIONS=(… lto)` makepkg compiles ring's C code to GCC LTO bytecode, which Rust's default linker (rust-lld) can't read, and the link fails with ring's `ring_core_*` symbols undefined (found by the user's soak build, 2026-10-07). Its `build()` and `check()` add `--remap-path-prefix` to `RUSTFLAGS`, mapping the build folder (`$srcdir`) to `/usr/src/sealwax` and Cargo's home (`$CARGO_HOME`, else `~/.cargo`) to `/usr/src/cargo`, so the panic locations in the binary name no path of the machine that built it (2026-10-09; makepkg had warned "Package contains reference to $srcdir"). The app keeps no `CARGO_MANIFEST_DIR` path either: the self-tests find `tests/theme/` beside the script they run. The user's install: `cd .local/package && makepkg --cleanbuild --force --nodeps -si`.

A command line with no Sealwax running asks the session bus to start the installed service and hands its `mailto:` links to it. Development builds (`.Devel`) have no service file and start directly; run `target/debug/sealwax` for logs.

**Packaging Sealwax elsewhere** (Nix, other distributions; 2026-10-19, [ADR-008 amendment](DECISIONS.md#adr-008-amendment--packagers-may-build-in-the-projects-client-id-2026-10-19)): set `SEALWAX_MICROSOFT_CLIENT_ID` when building, and Sign in with Microsoft works in your package as in the release packages. You may build in the project's own client ID: ask for it in an issue. It is a public client's ID, not a secret, but sign-ins through it count as the project's app, so say where the package is published. Without one, your users put their own registration's ID in `config.toml` ([OAUTH-SETUP.md](OAUTH-SETUP.md)).

## Making a release

Releases follow [ADR-021](DECISIONS.md#adr-021--a-public-repository-releases-on-github-and-the-aur-2026-10-09): a tag `vX.Y.Z` and a GitHub release with the package, which people install and update with INSTALL.md's command; since 1.3.0 also the Flatpak in Sealwax's own Flatpak repository ([ADR-027](DECISIONS.md#adr-027--a-flatpak-from-sealwaxs-own-repository-2026-11-11)). There is no AUR package ([ADR-021 amendment, 2026-10-18](DECISIONS.md#adr-021-amendment--no-aur-package-2026-10-18)). A plain push reaches no one's computer.

1. **Version and notes:** set `version` in `Cargo.toml`'s `[workspace.package]` (then `cargo metadata --format-version 1 >/dev/null` and the same with `--manifest-path fuzz/Cargo.toml` update both lock files), add a `## X.Y.Z — date` section to `CHANGELOG.md` in plain words and a `<release version="X.Y.Z" date="…">` with two or three sentences at the top of the metainfo's `<releases>`, check `python3 tools/flatpak-cargo-sources.py --check`, and update the version in README, INSTALL and the user guide where they name it. Commit, run `bash tools/ci.sh --ui`, then tag: `git tag -a vX.Y.Z -m "Sealwax X.Y.Z"` and `git push origin main vX.Y.Z`.
2. **Build:** `python3 tools/release.py build` runs `tools/package-source.py` and makepkg on the tagged commit (adding `--nodeps` where Rust isn't a pacman package). It stops when `package-source.py` finds no Microsoft client ID to build in, and so does `tools/flatpak.py build` on a tagged commit (2026-12-30). makepkg runs in `/var/tmp/sealwax-build`, removed afterwards, because it records the folder it runs in inside the package (`.BUILDINFO`); the step stops if the package still names the builder's home folder, and `release.py github` checks the files again before uploading them. Then it writes to `.local/release/X.Y.Z/`: the package `sealwax-X.Y.Z-1-x86_64.pkg.tar.zst`, the same file as `sealwax-x86_64.pkg.tar.zst` (the name INSTALL.md's download command asks for through `releases/latest`), `sealwax-X.Y.Z-x86_64.tar.gz` (the package's `usr/` files, owned by root, in name order, for `sealwax-bin`), `THIRD-PARTY-LICENSES.txt` (the one in the package), `sealwax-x86_64.pkg.tar.zst.sig` and `SHA256SUMS`, with the commit they were built from in `COMMIT`, which isn't uploaded. The `.sig` is a detached signature of the package by the release key, which is the Flatpak repository's key in `.local/flatpak/gpg` (or `SEALWAX_FLATPAK_GPG_HOME`): Update Now installs only a package whose signature verifies with the key the installed package holds ([ADR-021 amendment, 2026-12-18](DECISIONS.md#adr-021-amendment--update-now-signed-releases-installed-through-polkit-2026-12-18)). The step stops unless the signature verifies with `packaging/release-key.asc`, the key's public half; after a new key, export it there (`gpg --homedir .local/flatpak/gpg --armor --export > packaging/release-key.asc`) and commit it before the tag. The package installs it as `/usr/share/sealwax/release-key.gpg`, with Update Now's root helper `packaging/install-update` (`/usr/lib/sealwax/install-update`, tested by `tools/test_install_update.py`) and its polkit action.
   **Then the clean-container install test** (ML-095; for 1.0.0 and its release candidates, the owner's word on 2026-10-21): `bash tools/install-test.sh .local/release/X.Y.Z/sealwax-X.Y.Z-1-x86_64.pkg.tar.zst` installs the package with pacman in a fresh `archlinux:base` container, checks that every library the binary links is there, that the license files are installed and that `/usr/bin/sealwax` holds no self-test code, starts it headless to its first frame, and runs `sealwax-selftest` (mounted from `target/debug/`, or `SEALWAX_SELFTEST_BIN`; build it from the release's commit with `cargo build -p sealwax-uitest`) on the container's libraries over a fictional mailbox (`tests/selftest/install-smoke.sealwax-test`: the window, a message in the reader, its web process in WebKit's sandbox). The container runs with seccomp and Docker's masked `/proc` paths lifted, for that container only, so bubblewrap can make the sandbox; it is removed afterwards, and its log and screenshot go to `.local/install-test/<time>/`. Needs a running Docker daemon (`sudo systemctl start docker`, the owner's) and pacman's mirrors.
   **Then the Flatpak:** `python3 tools/flatpak.py build` builds `git archive` of the tagged commit with the release manifest, the Microsoft client ID added to a copy of it beside the sources as `tools/package-source.py` finds it, into `.local/flatpak/release/X.Y.Z/repo`, and checks the build (the metainfo and desktop file validate, the metainfo has the version's release, `/app/bin/sealwax` holds no self-test code or home path). `SEALWAX_FLATPAK_URL=https://pixdevsapps.github.io/sealwax-flatpak/ python3 tools/flatpak.py site` signs that commit into `.local/flatpak/site/repo` (the last three commits kept, static deltas, AppStream data) and writes `sealwax.flatpakrepo`, the `.flatpakref` and `index.html`. The signing key is `.local/flatpak/gpg` (`SEALWAX_FLATPAK_GPG_HOME` names another folder), made once with `tools/flatpak.py keygen`; it is never committed, and the owner keeps a copy elsewhere.
3. **GitHub:** `python3 tools/release.py github` creates the release `vX.Y.Z` with those files, the Flatpak's `.flatpakref` from `.local/flatpak/site/` and `CHANGELOG.md`'s section as its notes (`gh`, the tag already on GitHub). INSTALL.md's Flatpak command downloads that `.flatpakref` through `releases/latest`, so every release must carry it ([ADR-027 amendment](DECISIONS.md#adr-027-amendment--the-install-command-fetches-the-flatpakref-from-the-latest-release-2026-11-12)); the step stops if `tools/flatpak.py site` hasn't written one. It also stops unless the files are from the tagged commit (`COMMIT`), match `SHA256SUMS`, the package's signature verifies with `packaging/release-key.asc`, and origin's tag names that commit: after a tag has moved, build again. Then `python3 tools/flatpak.py publish` pushes the site to `PixDevsApps/sealwax-flatpak` as one commit with no history, as PixDevsApps with the no-reply address whatever git's own identity is (`site` and `publish` take only a build of the tagged commit that passed its checks; `tools/test_release.py` covers the refusals); its GitHub Pages serve it, and Flatpak users get the update with their next `flatpak update`. (Once, before the first: `gh repo create PixDevsApps/sealwax-flatpak --public`, then after the first push Pages from `main`, `/`.)
4. **AUR (not used since 2026-10-18):** `python3 tools/release.py aur` clones or pulls `ssh://aur@aur.archlinux.org/sealwax-bin.git` into `.local/aur/sealwax-bin/`, writes its PKGBUILD from the template with the version and the tarball's SHA-256 (checking that its `depends` and `optdepends` match `packaging/PKGBUILD.in`), downloads the release's tarball to verify the sum (`makepkg --verifysource`), writes `.SRCINFO` and pushes. It needs the owner's AUR account with their SSH key; `SEALWAX_AUR_SSH_KEY=<key file>` names the key when ssh doesn't find it. (Never run: the AUR closed new accounts on 2026-10-09, and the owner dropped the AUR package on 2026-10-18. The step and `packaging/aur/` are kept, unused.)

Step 3 publishes, the GitHub release and the Flatpak (and step 4 would): an agent runs them only on the owner's word.

