# Architecture Decisions

Synced: 2026-10-12

The repository docs are the canonical project memory ([ADR-012](#adr-012--repository-docs-canonical-notion-as-a-mirror-2026-10-04)). Dated entries describe the state at that date; newer entries and amendments take precedence. ADRs written before the naming decision call the app "Mail", its working name; it is **Sealwax** ([ADR-010](#adr-010-accepted--sealwax-2026-10-04)).

---

Use this page for decisions with meaningful long-term cost. Keep each entry short, dated and explicit about alternatives. Change an accepted decision with a dated `###` amendment under it; do not rewrite history. Status moves Proposed → Accepted when the user decides or a spike provides the evidence; say which. Library facts below were checked against crates.io and the crate sources on 2026-10-04.

| ADR | Title | Status (2026-10-06) |
| --- | --- | --- |
| 001 | Standalone native application | Accepted (user request) |
| 002 | GTK4 + libadwaita + WebKitGTK 6 | Accepted (S2 and S7 evidence) |
| 003 | Layering with an engine crate; tokio only there | Proposed; store pattern measured in S3, desktop integration in S6, the application shell built in M1, the engine service and autodetect built in M2 |
| 004 | Follow the live Omarchy theme | Accepted (user request); built in M1 |
| 005 | SQLite with FTS5 plus a blob store | SQLite + FTS5 accepted (S3 evidence); schema additions from S1; schema v1 and the blob store built in M1; schema v2 (the account key) and folder sync state in M2; v3–v6 in M3; v7 (the op queue, the overlay in the rows) in M4; v8 (the senders whose images load) in M5; v9 (drafts, the outbox, contacts) in M6 |
| 006 | IMAP library and state-driven sync | Accepted (S1 evidence, GO): async-imap with a mandatory raw layer, UIDNEXT-window recovery; the connection layer built in M2; the sync core and actor in M3; the op queue's writes in M4; parts and originals on demand in M5 |
| 007 | SMTP, MIME and privacy defaults | Proposed; S7 confirmed the MIME side with amendments; the SMTP login check built in M2; interop checked on the testbed, rendering in real clients the user's own test (user decision, M6 start); the builder, submission and APPEND built in M6 |
| 008 | OAuth2 and secrets | OAuth for Microsoft in 1.0; Sign in with Google deferred to 1.x (user decisions); mechanism accepted on S5's evidence (GO, 2026-10-05); secrets keyed by the account key in M2 |
| 009 | Settings in files: config.toml, keys.toml, accounts.toml | Proposed; config.toml and keys.toml built in M1, accounts.toml in M2, its signatures and identities in M6 |
| 010 | Name and app-id | Accepted (user decision): **Sealwax**, `io.github.pixdevsapps.Sealwax`; code renamed 2026-10-04 |
| 011 | Reading pane: approach A with hardened WebKit | Approach A accepted (S2 evidence) with amendments; memory judged as PSS with a live-view cap (user decision); built in M1; conversations, links, remote content per sender and print in M5; memory measured live in M5, NVIDIA's mappings counted in the GPU budget (user decision, M5 gate) |
| 012 | Repository docs canonical, Notion as a mirror | Accepted (user decision) |
| 013 | Lean 1.0 scope | Accepted (plan approval); amended at the M0 gate (background mode P0) |
| 014 | WYSIWYG composer in an editable WebKit view | Format accepted (user decision); mechanism confirmed by S7 with conditions (no acceleration); the user's fcitx5 check passed the latency bar (2026-10-06); the composer in its own window (user decision, M6 start); built in M6, its live typing and scrolling measured |
| 015 | Op queue: optimistic overlay, Undo, at-most-once send | Accepted (user decisions): triage at the M4 gate, the at-most-once send and the outbox at the M6 gate |
| 016 | Conversation threading | Proposed; alias table and merges confirmed in S3, inputs in S1; built in M1; the conversation view is the reader's, the list keeps message rows (user decision, M5 start); built in M5 |
| 017 | Keymap: scoped one-key shortcuts under Omarchy rules | Built in M1; new keys wait for the user; M1's proposed keys accepted (M1 gate), the list's own M4 keys accepted (M4 gate), M5's keys accepted (M5 gate), M6's keys accepted (M6 gate) |
| 018 | Logging and privacy | Accepted (plan approval); amended after S1 (third-party trace logs); the caps and autodetect's requests built in M2; the HTML parser capped in M6 |
| 019 | Corner radius follows Hyprland | Accepted (user decision at the DESIGN gate); built in M1 |
| 020 | Folders and rules: Sieve run by Sealwax | Accepted (user decision, 2026-10-09); built: folders (A1), the Sieve subset (A2), the rules on new mail (B1) and in the app (B2); the user's review next |
| 021 | A public repository, releases on GitHub and the AUR | Accepted (user decisions, 2026-10-09): 0.4.0; a fresh public repository; GitHub Releases and `sealwax-bin` on the AUR (waiting: the AUR closed new accounts the same day); no update check in Sealwax. Amended 2026-10-18 (user decision): no AUR package; GitHub Releases only. Amended 2026-10-20 (user request): Check for Updates…, run only by the user. Amended 2026-12-18 (owner request): Update Now, signed packages installed through polkit |
| 022 | The headless checks run GTK's Broadway daemon with a patch of Sealwax's | Accepted (2026-10-19) as a stopgap: GTK 4.24.1's daemon aborts in about 30 of the 81 CI scripts; dropped once a GTK release fixes it |
| 023 | Group by sender and List-Unsubscribe | Accepted (user decisions, 2026-10-29), for 1.1; being built |
| 024 | Pinned senders | Accepted (user decisions, 2026-10-31); built in 1.1.2, amended for 1.1.3 and 1.1.4 |
| 025 | Workspace hygiene: a lint policy, the MSRV and dependency checks in CI, the spikes archived | Accepted (owner, 2026-11-04); built in 1.1.8 |
| 027 | A Flatpak from Sealwax's own repository | Accepted (owner, 2026-11-11), for 1.3.0; not on Flathub |
| 028 | Help without GitHub: the online guide, a support address and About in the app | Accepted (owner, 2026-11-13), for 1.3.2 |
| 031 | Open With: the user's own commands from config.toml | Accepted (owner, 2026-11-18, on issue #39), for 1.6.0 |
| 032 | 1.6.1: PGP on send through the user's GnuPG; encrypted drafts stay local | Accepted (owner, 2026-11-18, on issue #32) |
| 033 | A language choice: Fluent catalogs built into the binary | Accepted (owner, 2026-12-04, on issue #52); stage 1 built (the registry, the Language dialog, the pseudo-locale) |
| 034 | TLS crypto from aws-lc-rs, with post-quantum key exchange | Accepted (owner, 2026-12-04); built on `work/tls-aws-lc` |
| 035 | Load Older Mail…: back to a day or the whole folder; `first_sync` per account | Accepted (owner, 2026-12-06, on issue #59); built on `work/issue-59` |
| 036 | A local encrypted backup: one age file, restored only into an empty profile | Accepted (owner, 2026-12-15, on issue #54); released in 1.8.0 (2026-12-16) |

## ADR-001 — Standalone native application (2026-10-04)

**Status:** Accepted — user request, 2026-10-04.

**Decision:** Mail is a standalone native desktop application for Omarchy 4, written in Rust. It is not a web app, an Electron app, a terminal UI or an omarchy-shell plugin.

**Reason:** the user asked for a fast, beautiful, minimal client in Rust that adapts to Omarchy themes. A native app gets Wayland input methods, the portals, the keyring and real windows; a shell plugin can't host a message reader or composer.

**Consequence:** an unread-count bar widget is a separate, later item (1.x), built on the plugin pattern of the user's Hertz Radio and Scarlett Control plugins.

## ADR-002 — GTK4 + libadwaita + WebKitGTK 6 (2026-10-04)

**Status:** Proposed. S2 (rendering, security, NVIDIA) and S7 (composer) confirm it.

**Decision:** gtk4-rs 0.11 + libadwaita 0.9 (`v1_9`) + webkit6 0.6 (WebKitGTK 6.0, 2.52 installed), all on glib 0.22. Plain gtk4-rs with an `ActionId` registry, as in Stet; no relm4.

**Reason:**
- Stet already proves this stack on this machine (ADR-002 there, accepted after its M0), including the Omarchy theme follower this app reuses.
- HTML mail needs a real browser engine. WebKitGTK has the controls a mail reader needs: `enable-javascript-markup`, a construction-time `default-content-security-policy`, content filters, custom URI schemes, an ephemeral network session, isolated script worlds, `related-view` process sharing and printing.
- libadwaita's CSS variables let one generated stylesheet recolour every widget.

**Alternatives:** Qt 6 / QML through cxx-qt (Hertz) with QtWebEngine: a heavier engine (282 MiB installed) and a C++ bridge. iced, Slint or GPUI: no HTML engine, so HTML mail would need an embedded browser anyway.

**Consequence:** WebKit's web processes cost memory and start in roughly 100–300 ms, so views are pooled, share one process and stay off the startup path. Rendering on NVIDIA (nvidia-open 610) is unproven until S2.

### ADR-002 amendment — S2 and S7 results (2026-10-04)

**Status:** Accepted on spike evidence. WebKitGTK renders correctly on nvidia-open 610 without workarounds — no blank frames in 63 bodies, open p95 17.4 ms, scrolling p95 6.95 ms at 144 Hz — and the editable view meets the composer's typing bar.

**Further consequences:**
- WebKit pages are memory-heavy: about 45 MiB of GPU memory per accelerated page plus a surface as tall as the whole body; the app plus WebKit's network process already take 274 MiB RSS before any message is shown. Reader and composer views therefore render with `hardware-acceleration-policy = NEVER` (no GPU memory, a 4× faster cold start, scrolling still at 144 Hz).
- WebKit paces its own frames with a 60 Hz timer here; inside approach A the GTK side still scrolls at the monitor's rate.

### ADR-002 amendment — GTK's default renderer stays; start-up a little over its bar (2026-10-21)

**Status:** Accepted — the owner's answer on the sign-off sheet (D23, "Keep Vulkan"), 2026-10-21.

The performance pass measured, live (TESTING.md "The performance pass, live"): with GTK's default renderer here (Vulkan), process start → first painted frame p50 ~402 ms warm, against the ≤ 400 ms bar (359 ms on 2026-10-05, before GTK 4.24.1 and NVIDIA 615), the window's UI memory 138.1 MiB without the driver's mappings; with GTK's GL renderer 353 ms but 182.6 MiB, over the 150 MB bar; scrolling the same with either. Sealwax sets no renderer: GTK's default stays, and 1.0's release notes say the warm start-up bar is missed by about 15 ms. A user can still choose with `GSK_RENDERER`.

**Reason:** about 15 ms once at start can't be felt; ~45 MiB more is held all day, in background mode too.

## ADR-003 — Layering with an engine crate; tokio only there (2026-10-04)

**Status:** Proposed.

**Decision:** `email-domain` ← `email-infrastructure` ← `email-engine` ← `email` (the app).
- domain: pure logic.
- infrastructure: local std I/O only (store, blobs, configuration, Omarchy readers, logging).
- engine: the only tokio user (multi-thread runtime, 2 workers): network, sync, the op queue, the outbox and secrets. Parsing and indexing run in `spawn_blocking`; the store writer is its own std thread.
- app: GTK only. It talks to the engine with plain `Send` messages over `async-channel` (commands in, coalesced events out). No tokio type crosses into the app.

**Reason:** Stet avoids tokio, but mail can't: async-imap, reqwest, hickory-resolver and oo7 all need a runtime (Hertz already runs tokio in its infrastructure). Isolating it keeps the GTK thread clean and the app crate testable.

**Consequence:** every engine API is message-based. The GTK thread never runs SQL; reads go through a pool of two read-only connections on worker threads.

### ADR-003 amendment — the store pattern measured in S3 (2026-10-04)

S3 ran the GTK thread with no SQL at 100k messages. The pattern to keep: two read-only readers that serve the newest request first; one writer that commits and emits list diffs; one maintenance thread (checkpoints, see ADR-005); every reply carries the store's `store_version`, and the UI applies a page only when its version matches the last change it applied, because pages and change events travel on different channels.

### ADR-003 amendment — desktop integration measured in S6 (2026-10-04)

S6 ran the layering on the live desktop: SQL only on the reader thread (started in `startup`; the first page was ready 2 ms later), tokio only on the engine thread, and GDBus callbacks that run off the GTK thread only forward plain values over async-channel. Additions:

- **Single instance:** `HANDLES_COMMAND_LINE | HANDLES_OPEN`. The `command-line`, `open` and `activate` handlers create the window or take a hold synchronously; when a handler returns with neither, GApplication shuts down and a window created later fails.
- **Background mode** is an application hold while it is on. Closing the window destroys it; a notification click or a launcher activation builds a new one. Quit stops the engine (LOGOUT) before `quit()` (51–91 ms).
- **Resume and network:** on logind `PrepareForSleep(false)` and when `GNetworkMonitor` reports the network back, drop and reconnect every connection at once. Never wait for a socket to fail: a silently dead connection went unnoticed for 10 s.
- **Startup:** nothing but building the window runs on the GTK thread before `present()`. The first frame binds only the visible rows, and the list grows in steps of about 40 rows per frame (M1).

### ADR-003 amendment — the application shell built in M1 (2026-10-04)

Built as the S6 amendment says: an `adw::Application` subclass whose `command-line`, `open` and `activate` handlers build the window synchronously; background mode is a hold; signals, the exit timer and Quit share one quit path (`AppState::quit`). Additions:

- **A command line goes through the bus** when no instance runs: it asks the session bus to start the installed service and hands its `mailto:` links over (Stet's pattern, without `--wait`), so the running Sealwax never belongs to the terminal or browser that started it. Cost not measured (S6 suggests about 50 ms more); development builds have no service file and start directly.
- **Startup order:** early hooks run before GTK initialises (where the store's reader thread starts); after GTK's own startup the theme is read synchronously within its 500 ms budget (about 9 ms here), the settings files are read off the GTK thread, and the first window waits up to 150 ms for them, so its first frame already has the user's corners, fonts and keys.
- **The window reference is released on `window-removed`:** GTK 4 emits `destroy` only once nothing holds the window.

### ADR-003 amendment — the store's API as built (M1, 2026-10-04)

- **Requests** are typed methods on `Store` that return a `Reply<T>`, an async-channel receiver; dropping it cancels a read not yet started.
- **Opening:** `Store::open_in_background` keeps the opening SQL off the GTK thread.
- **Change events** carry exact per-view diffs, computed in the writer's transaction: positions removed before and inserted after the commit, rows changed in place, or a reload past 64 rows. Views register under a lock the writer holds from computing a commit's diffs until the commit, so a view never misses or double-applies a change.
- **Writer order:** interactive requests are served before pending full-text work and bulk batches.
- **Closing:** the app must call `close()` at quit; dropping the store doesn't wait for queued writes.

### ADR-003 amendment — the message list on the store (M1, 2026-10-04)

As built in M1:
- **Opening.** One thread opens the blob store and the store at `startup`, reads accounts and folders, and opens the first window's view (100 rows and today's section counts), then hands everything to the GTK thread. The first window waits for the first rows for at most 300 ms, alongside the settings' 150 ms. Headless with a 10k store this took 2.65–2.98 ms.
- **The model.** The list model applies change events strictly in version order. Pages apply only at the model's version; newer pages wait, and older ones are dropped and requested again. A version gap or `Reload` reopens the view.
- **Growth.** After every reset the list shows 40 rows, then grows by 40 a frame (S6's trim).
- **Search** re-runs `search` with a larger limit, because the store has no offset.
- **GTK 4.22 constraints:**
  - GtkListView creates ~205 new row widgets on every full reset.
  - It anchors row 0 under the viewport top.
  - It moves to row 0 when the focused row's widget dies.

  So the list notes its place before a reset, drops the focus for a same-view reload, and restores the place in the layout phase and the focus two frames later.

### ADR-003 amendment — the engine service and autodetect (M2, 2026-10-05)

Built in M2 (`engine::service`, `engine::autoconfig`).

- **The service:** one thread (`sealwax-service`) runs the engine's two-worker runtime and the command loop. The app starts it once the first frame is painted, so neither the engine nor the keyring delays it, attaches its `EngineLink` to the engine's channels, and stops it before the store closes. Stopping takes under 1 ms when nothing is in flight.
- **One store:** the app holds the store in an `Arc` and lends it to the engine, which writes what it syncs; the app closes it at shutdown, after the engine has stopped.
- **Order of work:**
  - autodetect and login checks run side by side;
  - adding, removing and reconciling accounts run in one lane, one job at a time, after `recover()` has finished what a crash interrupted;
  - each account has one sync task (connect, folder list, first INBOX sync), which is aborted and awaited before the account is removed.
- **Accounts:** the app sends `Command::Accounts` after every read of `accounts.toml` without mistakes. A faulty file sends nothing, so a typo never detaches an account. In M2 a sync runs once per start and once per added account; re-sync, IDLE and retries are M3's.
- **Self-tests** start no engine unless a script asks (`engine-start`), so the setup scripts keep their fake one.
- **Autodetect:** its lookups live in `engine::autoconfig` behind a `Network` trait (MX, SRV, CNAME, addresses, an HTTPS GET, the TLS check); its rules, presets and parser are pure code in `domain::autoconfig`. One detection is one future over all sources, so dropping it cancels every lookup. A preset answers without building any network. Tests drive the pipeline with a scripted `Network` on paused tokio time; real lookups run only in `devtools/autodetect-measure` and one ignored test.

### ADR-003 amendment — resume and network as built (ML-048, M3, 2026-10-05)

Built in M3. The app watches logind's `PrepareForSleep` (a read-only subscription on the system bus, connected asynchronously) and GIO's network monitor, both only for the engine it starts, and sends `Command::Reconnect` after a resume and when the network comes back. GIO picked `GNetworkMonitorNM` here, which connects to the system bus synchronously, so the monitor is first created on a thread of its own; GIO keeps it as the process's default and emits its signals on the main context. The engine acts on `Reconnect` from M3's phase B.

### ADR-003 amendment — the engine's actors (M3 phase B, 2026-10-05)

Built in M3.
- **Tasks:** the runtime keeps its 2 workers. Each account is one task (the command connection's loop) with its IDLE task and, while downloading, a body task.
- **Commands and stop:** commands reach an account's actor over a channel; `Reconnect` and stop arrive through a `watch`, so every network wait is abandoned at once.
- **Events:** statuses are sent only when they change, and `SyncProgress` at most 10 a second per account, always with the last batch's numbers. The store's change events stay exact, as before; a pass that changes nothing publishes nothing. This is how ML-040's "coalesced to ≤ 10/s" was read, a proposal for the user.
- **Stopping:** `Engine::stop` LOGOUTs within 300 ms per connection and aborts after 1.2 s.
- **Reconnecting:** on resume and when the network comes back the app sends `Reconnect`, which drops every connection of every account and connects again at once (S6).

### ADR-003 amendment — background mode as built (M7, 2026-10-07)

Built in M7; accepted at the M7 gate (the user's delegation, 2026-10-07).
- **The hold** follows `[background] enabled` (on by default, [ADR-013](#adr-013-amendment--background-mode-on-by-default-notifications-show-sender-and-subject-m7-start-2026-10-06)) and changes as soon as `config.toml` does; with it off and no window left, Sealwax quits through the one quit path. A start through the service file (a launcher, or `sealwax` in a terminal where the file is installed) has no window yet either when the settings are read: its request comes as a message of its own and is waited for, ten seconds at the most (issue #67). `--background` holds until a main window has shown, even with background mode off, so an autostart entry still means "sync from login".
- **The engine without a window:** when Sealwax starts with no main window (`--background`, or a composer opened alone), the engine starts once the store and the settings are read, with the desktop watch (resume and network), and only once: a window shown later never starts a second engine. Start → engine running with its accounts p50 47.4 ms (release, headless).
- **A closed window is freed** with its list and reader: the window's handlers look the window and the list up through `AppState`, and no closure the window owns keeps a clone of `Window`, `MessageList` or `Reader` (`background-memory` and `assert-freed` check it). Before the fix every close and reopen kept about 7.5 MiB (debug: 155.7 → 381.2 MiB over 30 cycles); after it memory stays flat. A window built again creates its reader after its own first frame; activation from background mode → first frame p50 63.8 ms, p95 67.1 ms (release, headless).
- **Opt-in autostart** (PRD D6's P1 part) is Start Sealwax at Login: an XDG autostart entry running `sealwax --background`, written only after the user agrees; Omarchy runs XDG autostart entries through uwsm and systemd's generator (read on this machine, 2026-10-06).

### ADR-003 amendment — the UI model is its own crate (2026-11-04)

**Status:** Accepted (the owner, 2026-11-04: the architecture review's decision 3).

**Decision:** `sealwax-ui-model` (`ui-model/`) sits between domain and infrastructure: `sealwax-domain` ← `sealwax-ui-model` ← `sealwax-infrastructure` ← `sealwax-engine` ← `sealwax`. It holds what was the UI half of domain: the action registry (`actions`), the keymap and `keys.toml` (`keymap`), the command palette's matcher (`fuzzy`), the theme and its stylesheets (`theme`), the window layout (`layout`) and the search field's suggestions (`search_hints`, was `search::hints`). Pure like domain: no I/O, no GTK, `#![forbid(unsafe_code)]`. What `config.toml` says about appearance (the corner radius and the two fonts) stays in domain as plain values (`domain::appearance`), re-exported by `ui_model::theme`; the settings files' shared TOML diagnostics are `domain::settings_file`. The fuzz targets that reach these modules call `sealwax_ui_model::fuzz` (`keys`, `search_hints`, `theme`).

**Reason:** "domain" had come to mean two contexts: mail and the window. The UI half (7.2k lines, GTK and WebKit vocabulary) was used by the app alone, with infrastructure reading the theme's and the layout's files, and every edit there rebuilt the store and the engine. The engine doesn't depend on the new crate.

**Consequence:** a change to a key, a colour or the layout rebuilds infrastructure and the app, not the engine's own code. No behaviour changes: the same tests moved with their modules (the theme's snapshots, the user guide's key table).

## ADR-004 — Follow the live Omarchy theme (2026-10-04)

**Status:** Accepted — user request, 2026-10-04.

**Decision:** Port Stet's theme follower ([INTEGRATIONS.md](INTEGRATIONS.md#omarchy-theme)):
- read `~/.local/state/omarchy/current/theme/colors.toml` through `omarchy-theme-color --file … --all`, with Stet's Rust cascade as the fallback;
- map the palette to libadwaita CSS variables and `adw::StyleManager` ForceDark/ForceLight from `mode`;
- reload live with a GFileMonitor on `current/` (`theme.name` ChangesDoneHint, `theme` Renamed), debounced 150 ms, waiting ≤ 500 ms before the first window;
- follow the fontconfig `monospace` family for the chrome;
- regenerate the reader and composer WebView stylesheets on every change.

Mail adds roles: avatar tints (Stet's `distinct`), the unread accent and chips. Outside Omarchy the built-in palettes apply.

**Consequence:** no hook script and no writes under `~/.config`. Roles map to palette *positions*, never hue names (matte-black's `green` is amber).

### ADR-004 amendment — the theme follower as built in M1 (2026-10-04)

Built as decided, with these details:

- The palette is read through `omarchy-theme-color`; the built-in cascade matches its output for all 22 stock themes. `shell.toml` is the theme's generated file with the user's merged over it, as omarchy-shell reads it; it supplies the text size, the control states and the spacing.
- **Lead decisions (2026-10-04):**
  - secondary text keeps DESIGN's 35 % mix where that reaches 4.5:1 against the window and list backgrounds, and mixes less where it doesn't (six stock themes; lowest now 4.51:1);
  - the selected chip keeps the accent where it reaches 4.5:1, else the more readable of accent and foreground;
  - borders are `lighter_background` mixed 8 % (dark) or 14 % (light) toward `foreground`, as the approved mock computed them.
- Status colours keep a theme's own red, yellow and green when every two are at least 20° of hue apart, and are turned otherwise (11 of 22 stock themes).
- Avatar initials take `readable_on(tint, #ffffff, #1b1b1f)`, at least 4.5:1 for any accent.
- Startup blocks for the first read up to 500 ms (about 9 ms here); forcing libadwaita's colour scheme costs about 18 ms more only when the session's scheme disagrees with the theme. Helper programs have deadlines (2 s; `hyprctl` 300 ms). `SEALWAX_OMARCHY_STATE` points the app at a scratch state folder for tests.

### ADR-004 amendment — account colours (2026-10-08)

**Status:** Accepted — the user's UI tweak, 2026-10-08 ("have an option to choose a beautiful muted color to that account").

An account may have a colour the user picks, the one colour in the chrome that doesn't come from the palette. Eight named colours (rose, clay, olive, sage, teal, slate, iris, mauve) are fixed OKLCH hues 35–55° apart; the theme layer sets their lightness and chroma per mode (0.74 and 0.065 on dark themes, 0.52 and 0.075 on light ones, as muted as the live theme's own colours at about 0.03–0.07) and moves the lightness away from the background until each reads at 4.5:1 on the window and the sidebar, in every stock theme (`domain/tests/theme.rs`). OKLCH rather than HSL keeps the eight equally light; palette positions couldn't give named hues (matte-black's `green` is amber). The colours reach CSS as `--sw-account-<name>-color`; the sidebar's heading name and synced dot take them, never the warning and error dots.

## ADR-005 — SQLite with FTS5 plus a blob store (2026-10-04)

**Status:** Proposed. S3 confirms throughput and checks that the system SQLite has FTS5 (otherwise rusqlite's `bundled` feature).

**Decision:** rusqlite 0.40 in WAL mode with `user_version` migrations that refuse a newer schema (Hertz `infrastructure/src/storage.rs`), FTS5 for search, one writer thread and two read-only readers. Raw messages live in a content-addressed blob store: folders 0700, files 0600.

**Reason:** one well-understood embedded database for metadata, overlays, the op queue and search; raw `.eml` files keep attachments streamable and the database small.

**Consequence:** the schema is checked against real servers in S1 before M1 builds on it.

### ADR-005 amendment — S3 results (2026-10-04)

**Status:** SQLite with FTS5 is accepted on S3's evidence; the blob store is built and measured in M1. At 100k synthetic messages (release, system SQLite 3.53.4): ingest 19,116 headers/s, FTS 10,324 messages/s, folder open ≤ 4.5 ms cold, the first 50 search results ≤ 34 ms cold, a one-message insert with its list diff p99 3.4 ms.

- Link the system SQLite (≥ 3.43) and refuse to start without FTS5; `bundled` isn't needed (3.53.4 has FTS5, `contentless_delete` and trigram).
- Schema v1 is S3's (accounts, mailboxes with counts, messages, threads with maintained counts, a per-mailbox conversation table, a Message-ID alias table, contentless FTS5, `store_version` and `meta`), adopted once S1 has checked its columns against real servers.
- **Checkpoints never run in the writer.** The writer's WAL hook only counts frames; a maintenance thread checkpoints at about 1,000 frames and then makes a tiny write so the WAL restart happens there. Otherwise the first commit after a checkpoint pays a ~10 ms WAL-header fsync (p99 38 ms under SQLite's default autocheckpoint).
- Search text is indexed in its own transaction after the header commit; sync batches stay at about 200 messages (500 headers with text hold the writer for up to 258 ms).
- CJK text is indexed as overlapping character pairs and queried as bigram phrases (unicode61 keeps a CJK clause as one token).
- Newest-first search walks the date index against the match set ("date first"); a date-ordered FTS rowid is faster but costs 51 % more index and half the indexing speed — decided in M7.
- Open (M7): diacritic folding. unicode61 folds å→a and ø→o but not æ, so "gar" finds "går".

### ADR-005 amendment — schema checked against the testbed in S1 (2026-10-04)

S1 synced S3's schema from Dovecot and Stalwart; schema v1 adds:

- mailboxes: the raw wire name (modified UTF-7), the hierarchy delimiter, the LIST attributes and resumable sync state (where an interrupted first sync continues);
- messages: a keywords column (a fixed flags bitmask loses custom keywords) and the stored References and In-Reply-To;
- ENVELOPE strings arrive RFC 2047-encoded and are decoded before display.

Real providers are still to check when test accounts exist.

### ADR-005 amendment — schema v1 and the blob store built (M1, 2026-10-04)

As built in M1:

**Schema v1:**
- S3's schema with S1's additions: folder wire name, delimiter, attributes, sync state; message keywords, In-Reply-To, References.
- Also: full recipient lists, Reply-To, List-Id, the body kind, and a `message_parts` table for body part references and attachments. S3's per-folder conversation table waits for the conversation list (ML-046).
- Index changes measured at 100k: the filter indexes hold `(folder_id, date, id, flag)` and `messages_date` holds `(date, id, folder_id)`, so filtered and multi-folder views read indexes in list order.
- Full text is indexed in its own transaction after each header batch. A high-water mark lets a restart index what a crash left unindexed.

**Blob store:** `ab/cd/<sha-256>`, 0700/0600, temp file + fsync + rename + directory fsync, each message stored once. The store reports orphans for the caller to delete. Throughput is bounded by fsync latency and grows with concurrent writers on this disk, so ingest prepares messages on 16 threads.

**At 100k:** 19,986 headers/s, 7,487 full-text messages/s, 2,695 messages/s end to end. The store needs SQLite ≥ 3.43 (FTS5 with `contentless_delete`); the package depends on `sqlite>=3.43`.

### ADR-005 amendment — folder sync state and server counts (M2, 2026-10-05)

Built in M2; no migration, since schema v1 already holds the attributes, `selectable` and the sync state.
- A folder list is upserted in one commit.
- A new folder without messages shows the server's STATUS counts; the first sync's start replaces them with the store's own, and the recount check skips exactly the new, empty folders.
- The first sync records `Start`, `Floor` (after each batch's ingest has replied) and `Finish` as separate small commits. A UIDVALIDITY change resets the folder through `Store::remove`.

### ADR-005 amendment — schema v2: the account key (M2, 2026-10-05)

Built in M2.
- Migration v2 adds `accounts.key` (unique; NULL for local accounts that no settings file lists: fixtures, self-tests, M1 stores) and `accounts.detached`.
- `remove_account` deletes an account and everything it owns in one transaction, deleting its full-text rows in rowid order (at 100k: 17.2 s in date order, 0.23 s sorted), and reports the raw messages no other account refers to.
- At 100,000 messages the transaction takes 3.8–4.0 s from a cold cache, while readers keep their p99 under 1 ms (under 5.4 ms with a warm cache). The writer is busy for the whole removal; batching it is possible if that hurts sync in M3.

### ADR-005 amendment — schema v3 to v5, All Inboxes pages and downloaded bodies (M3, 2026-10-05)

Built in M3's phase A by three agents, renumbered at the lead's merge.
- **v3** adds `messages.thread_index`: the 22-byte conversation block of an Outlook `Thread-Index` (ADR-016). Rows from before it have none.
- **v4** adds `folders.below_floor`, the server's messages under a folder's floor when last counted. It is a hint for the count check and the STATUS skip, recounted by the UID diff, never a reason to store or drop a row. A floor of 1 means nothing older is left; v4 sets it for every folder M2 synced completely.
- **v5** adds `bodies(blob_key, size, used)` with an index on `(used, blob_key)`, a trigger that drops a body with the last message that refers to it, and `message_parts.section` (the IMAP section of an attachment fetched on demand).
- **Sync writes:** a pass's changes go to the store by UID in one transaction with one exact change event (`sync_changes`); an account's folder list is replaced in one transaction, and folders gone from the server leave with their messages (`replace_folders`).
- **Body upgrade:** a downloaded body upgrades its header-only row in one transaction after its blob is durable. The row keeps its id and place and gets the blob key, `body_state` `Full` or `Text` (a large message rebuilt from its text parts), the parts with their sections, the snippet and a full-text row with the whole text; one change event lists it as changed. A full-text batch skips a message whose body already indexed it.
- **Disk cap:** the bodies used longest ago are evicted back to headers and preview (rows, snippets and full text stay), 200 per transaction, without a change event; their blobs are deleted after the commit.
- **All Inboxes pages:** a view over several folders merges the folders' index walks in one compound SELECT (no sort; only `offset + limit` rows read) for every filter. An unfiltered view whose folders hold at least half the store's messages walks the global date index instead. On 3–5 fixture accounts with 90,000–100,000 messages, deep filtered pages went from 0.7–5.4 ms warm (up to 50 ms cold) to 0.3–1.7 ms warm (≤ 17.7 ms cold). Opening All Inboxes took ≤ 32.3 ms cold, and one new message's diff p99 ≤ 5.2 ms.

### ADR-005 amendment — schema v6: the server's counts for windowed folders (M3 gate, 2026-10-06)

Built at the user's choice ("Show server counts").
- **Migration v6** adds `folders.below_unread`, the server's unread messages under a windowed folder's floor.
- **The counts the app sees** (the folder list and every change event's folder counts) are the store's own plus `below_floor` and `below_unread`. List views keep counting the rows the store holds.
- **Where they come from:** the account pass sets both from each windowed folder's STATUS, in one transaction against the store's own rows (`count_below`): MESSAGES less the stored messages, and UNSEEN less the stored unread, at most the messages below. A STATUS older than the store is ignored (another UIDVALIDITY, or a lower UIDNEXT or HIGHESTMODSEQ). A change event goes out only when the counts change.
- **Older mail** moves its messages and unread from below the floor into the store in one transaction, so the counts shown stay.
- **They remain hints:** never a reason to store or drop a row, recounted by the UID diff and the next STATUS. A new folder keeps showing STATUS counts until its first sync; a complete folder has nothing below.

### ADR-005 amendment — schema v7: the op queue and hidden rows (M4, 2026-10-06)

Built in M4's phase A.
- **The overlay lives in the rows:** `messages.flags` is what the user sees, the server's flags with pending ops applied, plus bit 256 while a pending move or expunge takes the message out of its folder. `messages.server_flags` holds the server's flags where they differ (NULL otherwise) and is what the sync engine reads and writes.
- **Hidden rows:** a row with bit 256 or `\Deleted` (whoever set it) is in no view, count or search. The five list indexes are partial on that and hold `flags`, so their walks stay covering.
- **New tables:** `op_batches`, `ops` (one change to one message, or to the server's mail below a folder's floor — its unread marked read, or all of it deleted for good) and `op_refusals`.
- **Measured at 100,000 messages** (release): S3's bars hold (folder open ≤ 12.8 ms cold, the one-insert diff p99 4.66 ms, pages as before); a flag change costs about 0.4 ms more at p99 because the date indexes hold `flags`; the migration takes about 1 s on the first start and leaves the file about 7 MiB larger.
- **Rejected:** an overlay table beside unchanged rows. Its anti-join made a deep page and every position count 6–7 ms slower, a frame's budget at 144 Hz on its own.

### ADR-005 amendment — schema v8: the senders whose images load (M5, 2026-10-06)

Migration v8 adds `remote_senders(address PRIMARY KEY, added) WITHOUT ROWID`: lower-case addresses whose remote images load without asking (ML-058), with when each was added. The list is the user's, not an account's: it stays when an account is removed. Its writes bump no store version and send no change event. The conversation view (ML-057) added no migration: `Store::conversation` walks v1's `messages_thread (thread_id, date)` index (≤ 1.66 ms cold for 150 messages at 100,000).

### ADR-005 amendment — schema v9: drafts, the outbox and contacts (M6, 2026-10-06)

Built in M6's phase A. Migration v9 adds:
- `drafts` (the composer's draft, its revision, whether its window is open, its Drafts-folder copy and the upload under way) and `draft_parts`;
- `draft_blobs` (every blob a draft ever named), which the disk cap's eviction and every orphan sweep leave alone, as they do the outbox's built messages;
- `outbox` (one send per draft: queued, sending, uncertain, sent; the built bytes, the envelope and the Sent copy's mark) and `draft_deletions` (server copies the store holds no row for);
- `contacts` and `contact_terms`, filled from the stored messages in the migration's transaction (0.74–0.82 s at 100,000 messages, +0.42 MiB) and kept on ingest (header transactions about 20–35 % slower).

Draft saves bump no version and send no event (p99 1.24 ms for a 200 KB body at 100,000 messages); outbox writes send one with `ChangeEvent::outbox`. Contacts are found by prefixes of the address, its domain and the name's words, folded (p95 ≤ 0.6 ms with the fixture's contacts, ≤ 13.2 ms with 50,000 more). `Store::reply_draft` (phase B) finds a quick reply's closed draft by the message it answers. A draft is uploaded to the Drafts folder 30 s after its last save while its window is open and 10 s after it when none is (phase B's integration: the quick reply keeps its draft closed while the user types).

### ADR-005 amendment — schema v10: search (M7, 2026-10-07)

Built in M7; its proposals accepted at the M7 gate (the user's delegation, 2026-10-07).
- **The query language** is pure code in `domain::search`: `parse`, and `parse_typed` for text as typed, where the last word is the start of a word until a space follows it (never inside quotes or for an excluded word). `from:`, `to:`, `subject:`, `has:attachment`, `is:unread|read|starred`, `before:`/`after:` (local days; six forms), quoted values, `-word`, `-"phrase"`, `-has:`, `-is:` and negated dates; prefixes need two letters or digits.
- **Plans:** FTS first when a term has at most 200 matches, date first otherwise; a query without words walks a date index; partial indexes within one folder. **Date first is kept** over S3's date-keyed rowid: measured faster warm, but 54 % larger and reachable only through a fresh index, which would lose the preview words of messages whose body isn't stored. "Every folder" leaves out Trash, Junk and detached accounts.
- **Folding, corrected:** `unicode61 remove_diacritics 2` folds å, but neither ø nor æ (S3's amendment said it folded ø). The index and every query store æ as "ae" and ø as "o", and queries also ask for the old spelling while old entries remain; `aa` and `oe` spellings stay unfolded. Attachment names are indexed in the body column; the 256 KiB body cap stays.
- **Schema v10** builds the date index again with `has_attachments` (the slowest combined shape went from 108 to 49 ms cold) and schedules one background pass over the index, through the full-text lane that yields to interactive writes: 24.7–25.0 s at 100,000 messages, a flag change meanwhile p95 ≤ 10.4 ms. Opening and migrating a v9 store of 100,000 took 84–113 ms (and 1,859 ms once, right after an unsynced 1.1 GB copy). v0.3.0 can't open a v10 store.
- **Rebuild Search Index** works in place, a few messages a transaction with automatic merging off and a merge at the end; it resumes after a restart, keeps the entry of a message whose body the store doesn't hold, and answers a second request with the first one's reply: 19.3–25.4 s at 100,000.
- **Measured** on the merged build (release, 2026-10-07, `bench-search`): the first 50 results of 38 shapes at 100,000 messages, worst p95 82.3 and 88.5 ms cold, 24.4 and 24.5 ms warm, against the 100 ms bar; the agent's runs 66.2–74.8 ms cold.
- `Query`, `Term` and the store's FTS expression print counts or lengths in `Debug` (ADR-018).

### ADR-005 amendment — schema v11: POP3 accounts (M8 phase A, 2026-10-07)

Built in M8's phase A; its proposals wait for the M8 gate. `pop3_accounts` marks an account as POP3 and records its first complete pass; `pop3_uidls` keeps each downloaded UIDL with the row it became (`ON DELETE SET NULL`), when it was downloaded, whether whole or header only, and when Sealwax deleted it on the server; a message and its UIDL are stored in one transaction, so a crash neither loses nor repeats one. `blob_deletions` hands the POP3 actor the raw messages that ops done at once left behind. A POP3 account's local folders (Inbox, Sent, Drafts, Junk, Trash, Archive) are complete from the start (`sync_floor` 1); its mail is never in `bodies`, so the disk cap never evicts it; `replace_folders` refuses an IMAP folder list for it, so a protocol changed in `accounts.toml` can't wipe local mail. The migration only creates tables.

### ADR-005 amendment — the HTML read for the search text (M9, 2026-10-07)

Built on the user's "HTML size cap". The search text and snippet of an HTML-only message come from its HTML's first 256 KiB (`message::HTML_PARSE_LIMIT`; 1 MiB before): html5ever's tree builder is quadratic in the nesting depth (the review's 990,000-byte nested lists: 19.8 s at sync on an idle machine, now 7.4 s). A reply or forward to an original with more HTML quotes its text (ADR-014's composer). The body text kept for the index stays 256 KiB.

### ADR-005 amendment — schema v12: building marks (M9, 2026-10-07)

`outbox.building` and `drafts.upload_building` record that a send's message or a draft's Drafts-folder copy is being built, until the build returns ([ADR-015 amendment](#adr-015-amendment--a-build-that-stops-sealwax-isnt-run-again-m9-2026-10-07)); v11 stores migrate with both clear, and a newer store is refused as before.

### ADR-005 amendment — rusqlite 0.43, SQLite 3.45.3 or later (2026-11-15)

rusqlite 0.43.0 with libsqlite3-sys 0.40.0, which clears RUSTSEC-2026-0459 (CVE-2026-119375, the SQLite that libsqlite3-sys 0.38 bundles) and brings rusqlite's own fixes since 0.40 (use-after-free fixes in APIs Sealwax doesn't call: sessions, column metadata, virtual-table filters). Sealwax was never exposed to the advisory: it links the system SQLite, not the bundled one, and opens only its own store. Since 0.43 rusqlite refuses to prepare empty or comment-only SQL; Sealwax prepares none. libsqlite3-sys 0.39 and later refuse to build against a system SQLite older than 3.45.3, so the store's check (`schema::check_sqlite`), the package's `depends=` and the docs move from 3.43 to 3.45.3; FTS5 with `contentless_delete` is still checked as before.

## ADR-006 — IMAP library and state-driven sync (2026-10-04)

**Status:** Proposed. S1 picks the library after a written comparison.

**Decision:**
- Default library: async-imap 0.12 (`default-features = false`, `runtime-tokio`), pinned exactly, with a thin raw-command layer. The 2-day S1 comparison is against io-imap 0.7.
- **Server notices are hints only.** async-imap drops unsolicited responses when its 100-entry buffer is full, so correctness comes from state-based re-sync: CONDSTORE, then `ENABLE QRESYNC` with `UID FETCH … (CHANGEDSINCE m VANISHED)`, otherwise a full UID-list diff. A UIDVALIDITY change resets the folder.
- async-imap returns `()` from APPEND, COPY and MOVE (APPENDUID/COPYUID are lost), so new UIDs are found with `UID SEARCH HEADER Message-ID`.
- Folder names are decoded from modified UTF-7 by our code; special folders are recognised by SPECIAL-USE, then by a name table (nb/nn/en: Sendt, Søppelpost, Papirkurv…).
- One command connection and one IDLE connection (INBOX) per account; other folders are polled.

**Alternatives:** imap-client 0.3 (moved to pimalaya/io-imap), imap-next (depends on imap-codec 2.0.0-alpha), io-imap 0.7 (blocking + sans-I/O, broad extension support, but 7 breaking releases in 4 months).

**Consequence:** COMPRESS (feature `compress`) and Gmail labels wait for 1.x.

### ADR-006 amendment — S1 results: GO (2026-10-04)

**Status:** Accepted on S1's evidence: on the testbed (Dovecot 2.4.5 full, Dovecot IMAP4rev1-only, Stalwart 0.16.24), 10k headers sync in 0.31–0.46 s (1.77–1.94 s at 50 ms RTT); a no-change re-sync takes p50 7.2 ms (CONDSTORE) and 29.9 ms (UID diff); IDLE delivers in p50 493 ms (Dovecot's own delay) and 1.0 ms (Stalwart); 30 of 30 randomized runs end with zero divergence; connections cut mid-FETCH, mid-IDLE, mid-APPEND and mid-MOVE lose and duplicate nothing — all **with the changes below**.

- **Library:** async-imap 0.12.0, pinned, with a **mandatory** raw-command layer that every command goes through. Its typed `fetch`, `store`, `search`, `list`, `expunge`, `noop`, `capabilities` and `id` calls don't check for NO or BAD: on all three servers a refused UID FETCH came back as `Ok(0)` and a refused UID SEARCH as `Ok(empty)`, which an op queue would record as done. The raw layer checks every completion, sees every untagged response and keeps APPENDUID/COPYUID. Other confirmed defects: the unsolicited-response buffer delivered 100 of 150 notices; an unparseable response (ESEARCH) kills the connection, with raw protocol bytes in the error text; trace logging prints the LOGIN password (ADR-018 amendment). io-imap 0.7.1 was as fast and more complete but isn't ready (six breaking releases in four months, an alpha codec, a blocking client); revisit at 1.x.
- **New UIDs** come from APPENDUID/COPYUID, falling back to the Message-IDs of UIDs at or above the target's UIDNEXT recorded before the write. `UID SEARCH HEADER Message-ID` is dropped: Stalwart never matches it, and recovering a lost APPEND reply with it duplicated the message.
- **Before every IDLE,** send NOOP and re-sync if it reports a change (Stalwart doesn't notify changes made between the last command and IDLE).
- **The account pass includes INBOX in its STATUS check** as a backstop (without it Stalwart diverged in 2 of 10 seeds), and **never trusts STATUS for the connection's own selected mailbox** (Dovecot returns a stale view).
- **Every read has a timeout**, IDLE start and DONE included.

Not yet verified: real providers (Gmail labels, XOAUTH2), the LOGIN fallback (every server offered PLAIN), COMPRESS, lossy links, long IDLE across suspend and resume, mailboxes far beyond 10k.

### ADR-006 amendment — the IMAP connection layer as built (M2, 2026-10-05)

Built in M2 on S1's raw-command layer.
- **Connect:** TLS from the first byte, or STARTTLS sent whatever the plaintext capabilities say; a NO, BAD, failed handshake or PREAUTH greeting ends the attempt, and capabilities are read again over TLS. AUTHENTICATE PLAIN; LOGIN only without PLAIN and without LOGINDISABLED; XOAUTH2 with a token from the caller. `ID ("name" "Sealwax" "version" …)` where offered; ENABLE QRESYNC where offered. TCP keepalive and a timeout on every read; 30 s for connect and login together.
- **Errors carry no server text:** refused logins are classified into `LoginFailure` (RFC 5530 codes, then provider texts, most of them unverified until test accounts exist) and the text is dropped.
- **Folder list:** `RETURN (SPECIAL-USE STATUS (MESSAGES UNSEEN))` where LIST-STATUS is offered, else LIST plus pipelined STATUS; roles by SPECIAL-USE, then the nb/nn/en name table.
- **First sync:** batches of 200 UIDs newest first: header fields and the first 1,024 bytes of the text (no ENVELOPE), parsed by mail-parser like whole messages, one store transaction per batch, then the floor; the next batch is fetched during the commit. 1,000 headers in 84–229 ms on the testbed.

### ADR-006 amendment — the sync core and body downloads as built (M3 phase A, 2026-10-05)

Built in M3 on S1's model and M2's connection, first sync and store.
- **Folder pass:** EXAMINE (CONDSTORE, or QRESYNC enabled), with a view kept current from every EXISTS, EXPUNGE and VANISHED; a UIDVALIDITY change resets the folder; an unfinished first sync continues. Then:
  - the one-round-trip fast path;
  - new UIDs (`UID FETCH n:*`, or SEARCH and batches of 200);
  - flags and keywords over the folder's window (`CHANGEDSINCE m VANISHED`, `CHANGEDSINCE m`, or a full scan);
  - the count check against EXISTS, with a UID diff as the fallback.

  Each step is one store transaction. VANISHED UIDs are matched against stored ones only.
- **Account pass:** UNSELECT pipelined with `LIST … RETURN (SPECIAL-USE STATUS (MESSAGES UNSEEN UIDNEXT UIDVALIDITY HIGHESTMODSEQ))`, else LIST and pipelined STATUS. The store's folder list is replaced by the server's; a folder pass runs only where STATUS differs from the store; a NO skips the folder until the next LIST. INBOX on the IDLE connection keeps a STATUS backstop. Passes over one folder are serialized by a per-folder async lock shared by an account's connections.
- **Which folders sync** (a proposal for the user): INBOX and the role folders, and any folder synced before (opened once); other folders show STATUS counts; `\All` never syncs by itself.
- **The first-sync window** (a proposal for the user): the messages of the last 90 days, at most 5,000 and at least 200, UID-contiguous from a floor; older mail loads 200 at a time below it.
- **Body downloads:** EXAMINE and a UIDVALIDITY check, then only `BODY.PEEK`. Up to 10 MiB by RFC822.SIZE the whole message, several per FETCH (≤ 50, ≤ 16 MiB). Larger ones by BODYSTRUCTURE: the header, every part's MIME header and the text/plain and text/html parts, rebuilt in the message's own MIME structure with attachments empty and their sections recorded for on-demand fetches. A missing UID or a new UIDVALIDITY answers `Gone`.
- **Verified on the testbed:**
  - 0 divergences in 40 of 40 randomized runs (Dovecot with and without QRESYNC, IMAP4rev1 Dovecot, Stalwart; polling only, the IDLE connection is phase B's);
  - mid-FETCH cuts of a first sync, a flag fetch and new mail lose and duplicate nothing;
  - a no-change account pass of the 10,000-message `perf` account took p50 5.9–7.3 ms on Dovecot, 0.3–0.7 ms on Stalwart and 8.8–35.1 ms with IMAP4rev1's full flag scans (worst 41.3 ms), within S1's bars;
  - 1 KB, 5 MB and 12 MB body fixtures stored within 82–109 ms of connecting on each server, the 12 MB one as 810 bytes, with nothing marked `\Seen`.

### ADR-006 amendment — the per-account actor as built (M3 phase B, 2026-10-05)

Built in M3.
- **At most three connections per account:**
  - the command connection: account passes, the opened folder, older mail, and INBOX where the server lacks IDLE;
  - the IDLE connection on INBOX;
  - a body connection, made on demand and closed after 60 s without work.

  Passes over one folder never overlap.
- **IDLE:** a pass, then NOOP (another pass on a change), then IDLE until a notice, 25 minutes or a reconnect; a pass on every wake. IDLE and DONE have 30 s timeouts; the end of the stream is a lost connection, made again at once.
- **Schedule** (proposals for the user): an account pass every 2 minutes, with INBOX's STATUS as the backstop; the opened folder at once and every 30 s; INBOX every 60 s without IDLE.
- **Resilience:**
  - NOOP (10 s timeout) before reusing a connection unused for 30 s;
  - reconnect at once after a drop, then a backoff from 1 s doubling to 5 minutes, jittered ×½–1;
  - `offline` only when connecting fails (since 2026-12-17 also when passes keep failing, below);
  - a refused login or a changed certificate stops the retries until `Reconnect`, a new password or a sign-in.
- **Verified on the testbed:**
  - new mail in the store p50 500 ms after APPEND on Dovecot (its own notification delay) and 6 ms on Stalwart;
  - cuts while idling and mid-FETCH, and a black hole lifted with `Reconnect` (all stored within 24 ms), lose and duplicate nothing;
  - 0 divergences in 80 of 80 randomized runs through the engine (four server variants, bursts and paced changes);
  - a 30-minute soak (four accounts, 2,548 changes, six faults) matched the servers at every check.
- **Not built:** a limit on IDLE's silence. A silently dead IDLE connection without `Reconnect` lasts until TCP keepalive ends it (about two minutes on a real network), meanwhile the 2-minute STATUS backstop keeps INBOX current.

### ADR-006 amendment — M3 gate decisions (2026-10-06)

**Status:** the proposals of M3's sync core and actor are accepted by the user ("accept the defaults", 2026-10-06), and a windowed folder shows the server's counts ("Show server counts").
- **Folders that sync by themselves:** INBOX, Sent, Drafts, Archive, Junk and Trash, and any folder opened once; other folders show STATUS counts until opened; `\All` never.
- **The first-sync window:** the newest 90 days, at most 5,000 and at least 200 messages per folder; older mail 200 at a time.
- **The actor:**
  - an account pass every 2 minutes, with INBOX's STATUS as the backstop;
  - the opened folder at once and every 30 s; INBOX every 60 s without IDLE;
  - IDLE re-issued every 25 minutes;
  - NOOP before reusing a connection unused for 30 s;
  - reconnect at once, then a backoff from 1 s to 5 minutes, jittered;
  - progress at most 10 events a second per account.
- **Counts:** a folder with older mail left on the server shows the server's totals: the store's own counts plus the messages and unread messages under the floor, from the account pass's STATUS (ADR-005, schema v6).

### ADR-006 amendment — the op queue's writes as built (M4 phase A, 2026-10-06)

Built in M4 on S1's raw layer, without the store.
- **Every write SELECTs its folder read-write** and checks its UIDVALIDITY first (a different one is reported for re-targeting); `[READ-ONLY]` is refused. The passes keep EXAMINEing. CLOSE and a plain EXPUNGE are never sent — one exception, 2026-11-12: `delete_below` empties a folder with a plain EXPUNGE where the server has no UIDPLUS (ADR-015's amendment of that date).
- **Flags:** `UID STORE +FLAGS.SILENT` and `-FLAGS.SILENT` in UID sets of at most 1,000 UIDs and 4,000 bytes, pipelined; keywords only where PERMANENTFLAGS keeps them (all three testbed servers list `\*`).
- **Moves:** UID MOVE where offered; else UID COPY, `\Deleted` and UID EXPUNGE with UIDPLUS; without UIDPLUS the source copies stay `\Deleted` (and hidden). COPYUID is read from the tagged or an untagged OK and **checked against the target's Message-IDs** before it is reported: Stalwart 0.16.24 writes both sets in ascending order whatever order it copied in, which would put the wrong body on a moved row. The check costs two round trips per move. On the COPY path nothing is flagged `\Deleted` or expunged until every message still in the source is accounted for in the target, by COPYUID or by a new message with its Message-ID, or of its size where it has none (one that was there before counts only when it is the same message); a server that copied only part of them is asked again. A quirk switch (`ConnectOptions::moves`) takes the COPY path on servers with MOVE.
- **Refusals** keep their response code for classification only: retry (a lost connection, timeout, BYE, `[UNAVAILABLE]`, `[INUSE]`, a NO without a code), refuse (`[TRYCREATE]`, `[NONEXISTENT]`, `[READ-ONLY]`, `[CANNOT]`, `[NOPERM]`, BAD), quota full (`[OVERQUOTA]`).
- **Server behaviour found:** Stalwart keeps a message once across mailboxes (a COPY into a folder that holds it adds nothing; flags are shared between the copies). IMAP4rev1-only Dovecot answers COPY with COPYUID without advertising UIDPLUS.
- **Measured** (release, testbed): flags on 500 messages p50 11.9–14.0 ms; a move of 500 p50 32.1 ms (Stalwart, MOVE), 60.9 ms (Dovecot, MOVE), 68.4 ms (IMAP4rev1 Dovecot, COPY).

### ADR-006 amendment — new mail refreshes the flags of rows already held (M4 phase B, 2026-10-06)

Found by M4's randomized triage suite: the folder pass's new-mail fetch also updates the flags and keywords of fetched UIDs the store already holds. These are rows the op runner re-homed into a target above its stored UIDNEXT, which the flag scan doesn't reach; before the fix, a flag another client set just before the move never reached the store.

### ADR-006 amendment — parts and originals on demand (M5, 2026-10-06)

`Command::FetchPart` fetches `BODY.PEEK[<section>.MIME]` and `BODY.PEEK[<section>]` by the section the store recorded, and `Command::FetchOriginal` fetches `BODY.PEEK[]`, on the account's body connection after EXAMINE and the UIDVALIDITY check, ahead of body batches, one at a time, retried once after a cut. Nothing is stored and nothing is marked `\Seen`; a vanished UID or a new UIDVALIDITY is `Gone`. The reader uses them for a large message stored as its text parts: its attachments, its inline images (served as the type the stored message declares) and Show Original and Save as .eml. On the testbed a 12 MB original took 25–63 ms and its 4.4 MB attachment 28–43 ms, byte for byte.

### ADR-006 amendment — new mail reported per committed step (M7, 2026-10-07)

Built in M7. `Event::NewMail { account, folder, messages }` is sent from the account's actor as each step of a folder pass commits (not once per pass, which a cut after a commit would lose), for the rows at or above the UIDNEXT the store held, the UID diff's included. Never for a first sync (also after a UIDVALIDITY reset), older mail (`LoadOlder`), or the account's own moves: re-homed rows are never inserted again, and the actor's record of its moves (10 minutes) keeps out a move whose new UID stayed unknown. Mail that arrived while Sealwax was stopped is reported at the next start. Testbed, release: APPEND OK → `NewMail` median 1.7 ms on Stalwart and 497.8 ms on Dovecot (its own IDLE delay); end to end in background mode with no window, APPEND OK → the notification 10–23 ms on Stalwart (5 runs).

### ADR-006 amendment — POP3: the client and the account's actor (M8 phase A, 2026-10-07)

Built in M8's phase A; the proposals wait for the M8 gate.
- **The client** is Sealwax's own code over `net`'s sockets and TLS, no crate. Implicit TLS, or STLS right after the greeting with nothing else in plaintext; a refused STLS, a failed handshake or plaintext after STLS's `+OK` refuses the account. CAPA over TLS, before and after the login. SASL PLAIN, else USER/PASS, XOAUTH2 for a token (scripted only). RFC 2449 and 3206 codes classify refusals (the text dropped); `[IN-USE]`, `[LOGIN-DELAY]` and `[SYS/TEMP]` are `Busy`. UIDL is required (a server without it is refused at setup, `LoginFailure::NoUidl`); messages sharing a UIDL are left alone. RETR keeps the bytes and line ends as sent, up to 100 MiB; a larger message's header comes by TOP. Timeouts: 30 s to connect and log in, 60 s a reply, RETR 60 s plus its size at 16 KiB/s. Deletions happen only at a successful QUIT; a QUIT without its answer is unknown (on the testbed it had always deleted).
- **The actor:** one session per pass, at start, on `Reconnect`, on `Command::CheckMail` (Refresh, M8; IMAP accounts run an account pass for it) and every 5 minutes, never sooner than LOGIN-DELAY; newest first, stored 25 messages or 500 ms at a time; `NewMail` only after the account's first complete pass; the policy's deletions only of what the store recorded whole, by this session's numbers, never of oversized or shared-UIDL messages; a QUIT without its answer settled by the next listing; a busy maildrop changes no status; EXPIRE logged; the outbox runs beside the passes. POP3 accounts are password accounts in 1.0 (Microsoft would need a separate POP scope).

### ADR-006 amendment — a crashed actor started again (M9, 2026-10-07)

Built on the user's "Restart a crashed sync" (2026-10-07). An account's actor, IMAP or POP3, runs under a supervisor in its task: one that ends in a panic (imap-proto 0.17.0 panics on a reply code followed at once by a non-ASCII character, F15) is started again after the backoff a second failed connection waits (1 s doubling to 5 minutes, jittered; a run longer than 5 minutes starts the count over), the account showing offline meanwhile; one that ends on a stop (removal, quit, `accounts.toml`) stays ended, also when the stop comes during the wait; `Reconnect` restarts it at once. The IDLE connection goes with its actor. The log names the account's id and the count, never the panic's message. Verified against the fake IMAP server with imap-proto's real panic and with injected panics (IMAP's supervisor, POP3's actor); not on a real server.

### ADR-006 amendment — other mail programs' housekeeping folders left out (2026-10-09)

Built on the user's "hide Microsoft's housekeeping folders and the mailspring folders altogether if they are not needed, the mailspring folders does not show up in any other mail client I use" (2026-10-09). The folder list leaves out, before roles are assigned (`imap::hidden`): **Outlook's sync logs**, a top-level "Sync Issues" or "Synkroniseringsfeil" and every folder under it, on any server (Outlook on Windows writes them to Exchange mailboxes); **Notes and Outbox** at the top of a mailbox on Microsoft's servers (an IMAP host ending in `office365.com` or `outlook.com`), Outlook's sticky notes and the mail Microsoft's own apps haven't sent yet, where elsewhere such a folder is the user's; **Mailspring's folder**, "Mailspring" at the top or under INBOX, and the folders under it, each while STATUS says it holds no message (or it is `\Noselect`): mail Mailspring snoozes there shows the folder again, and a folder whose count the server didn't give stays. Left out means never stored, synced, counted, searched or offered as a move target; a store that held them loses them at the next account pass, as when a folder leaves the server (the store's own copies only). Names are matched case-insensitively on the decoded name; only the names seen are in the table (the English ones and the Norwegian "Synkroniseringsfeil" from the user's Outlook.com account), and another language's name joins when seen. There is no setting to show them; the server still has them. Verified with unit tests and against the fake IMAP server on all three flavours (a store holding the folders loses them; a snoozed message brings Mailspring's back); not run against a real server.

### ADR-006 amendment — a reply async-imap can't read no longer stops a folder (2026-10-22)

Built on the user's "add the parse-error classification with the sync stage, and the fallback so one unreadable message can't block a folder" (2026-10-22), after [issue #20](https://github.com/PixDevsApps/sealwax/issues/20): a Zoho account logged in and then failed every pass within half a second with "i/o error (other error)", Thunderbird syncing the same account. async-imap 0.12 reports a reply imap-proto 0.17 can't parse as an `io::Error` of kind `Other` whose text quotes the reply, and the reply stays in its buffer, so the connection is done; Sealwax showed it as a network error and fetched the same reply again on every reconnect. imap-proto skips an attribute it can't parse when it is at most one level of parentheses deep, but not deeper, so a multipart BODYSTRUCTURE it rejects, or a nested list in FLAGS, fails the whole response.

- **Told apart:** the raw layer reads such an error (by async-imap 0.12's texts "… during parsing of …" and "incoming data too large") as `ImapError::Unreadable(verb)`, "the server's reply to UID FETCH couldn't be read", naming the command's verb only, never its arguments or the reply; the greeting's is "the greeting". The actor logs it at warn as a reply that couldn't be read, not as a lost connection.
- **A way past it:** each account keeps an `Unreadable` across its reconnects, shared by its command and IDLE connections. A header FETCH (first sync, new mail, the UID diff, older mail) that fails so takes its folder a step down: the next pass asks without BODYSTRUCTURE (the row then has no body kind and no attachment clip), the one after that one message per FETCH; the message that fails alone is left out, with a warn naming the folder's id and the UID, and a FETCH that gets through takes the folder back to the full one. So a message whose BODYSTRUCTURE can't be read costs one reconnect; one that can't be read at all costs three, and the rest of the folder and new mail arrive. Left-out messages count as held in the fast path, STATUS and the count check, and are forgotten when the server no longer has them; the list is in memory, so a restart tries them again. Nothing of the reply is kept or logged.
- **Not covered:** a body download of a message too large to fetch whole still asks for its BODYSTRUCTURE and fails the same way; flag fetches, LIST and STATUS have no fallback (they name no single message). Issue #20's actual reply is not known; verified against the fake IMAP server on all three flavours with garbled BODYSTRUCTURE and FLAGS (the passes, a first sync, and the actor with IDLE), not on Zoho.

### ADR-006 amendment — imap-proto vendored with a nesting limit (2026-10-25)

**Status:** Accepted — the owner's word, 2026-10-25 ("vendor imap-proto 0.17.0 with upstream's two depth-limit commits backported, add tests, run CI and commit locally"), after a check of IMAP reading for the kind of fault found in lettre's SMTP reading.

**Found:** imap-proto 0.17.0 parses a BODYSTRUCTURE, and its body extensions, recursively with no limit on depth. About 370 nested multiparts (537 nested messages), well under 1 KB, overflow a 2 MiB stack in a release build, and a stack overflow ends the process, so a server could stop Sealwax at will, and again at each start while it kept sending it. imap-proto parses whatever response arrives, so anyone on the network path could also send it in place of the greeting on a STARTTLS port, before the connection is encrypted. Whether an honest server passes a deeply nested message on in its BODYSTRUCTURE was not checked.

**Decision:** Sealwax builds with imap-proto 0.17.0 vendored in `vendor/imap-proto/` through `[patch.crates-io]` (the workspace and `fuzz/`), the published crate with two commits from imap-proto's `main` applied: `f06dc5a0` (body extensions at most 8 deep) and `b93964df` (BODYSTRUCTURE at most 20 deep, [djc/imap-proto#212](https://github.com/djc/imap-proto/pull/212)), merged upstream on 2026-10-12 but in no release yet. They are upstream's code, unchanged, so the copy can be checked against both and dropped once a release has them. A deeper structure is a parse failure, which the amendment above already handles: the message comes without its BODYSTRUCTURE, after one reconnect, and the greeting's is "the greeting couldn't be read". [vendor/README.md](../vendor/README.md) says how to check the copy and how to drop it.

**Consequence:** imap-proto is no longer updated by `cargo update`. A real message nested deeper than 20 (forwards inside forwards) shows without its attachment clip, and if it is too large to fetch whole, its body can't be downloaded (that path has no fallback). Two tests hold it: a greeting nested 10,000 deep on a STARTTLS port is `Unreadable("the greeting")` (`engine/src/imap/connection/tests.rs`), and a message nested 10,000 deep costs one reconnect on all three fake-server flavours (`engine/tests/sync.rs`); against the published 0.17.0 both end their test process with a stack overflow.

### ADR-006 amendment — a host's addresses tried in a staggered race (2026-10-26)

Built on the user's "Start on item 3: the connect limit for each address in net::tcp" (2026-10-26), from the check of [issue #23](https://github.com/PixDevsApps/sealwax/issues/23) on 2026-10-25.

- **Found:** `net::tcp`, which every IMAP, POP3 and SMTP connection goes through, setup's checks included, tried a host's resolved addresses one after another with no limit for each. An address that drops packets, as a broken IPv6 route does, kept its connect waiting on the kernel's SYN retries (about two minutes), so the whole limit (30 s) went on the first address and the others were never tried: setup said "The server didn't answer in time", and every connection of an account timed out the same way (read from the code, not seen on a real network). An address that refuses or is unreachable at once was passed by, as now. Issue #23 had another cause (the reporter's provider blocks ports 465 and 587 over both families), so this is robustness, not #23's fix.
- **Decision:** a staggered race in the manner of RFC 8305 (Happy Eyeballs) instead of a fixed limit for each address, as autodetect's probe has. The families take turns, starting with the resolver's first address (RFC 6724's order); the next address is tried as soon as an attempt fails, or 250 ms after the last one started while the earlier ones go on; the first connection made wins and the other attempts are dropped. A fixed limit would cost its whole length on every connect over a broken route and would cut short a slow route that works; the race costs 250 ms and still takes a first address that answers late. The overall limit is unchanged.
- **Consequence:** when two addresses answer within the same moment, a server may see the loser's connection open and close before anything is sent. Autodetect's probe (`autoconfig::probe::connect`) keeps its own limit for each address. Two tests hold it (`engine/src/net/mod.rs`): `the_families_take_turns`, and `an_address_that_never_answers_doesnt_hold_up_the_next` (a refused port, a listener whose accept queue is full so that a connect to it hangs, then a live listener: the live one answers within 5 s; with the delay set to an hour it doesn't).

### ADR-006 amendment — a large message whose BODYSTRUCTURE can't be read comes whole (2026-10-26)

Built on the user's "Start item 5's small 1.0.x fixes, one commit each, as PLAN.md describes" (2026-10-26). It closes the gap the amendments of 2026-10-22 and 2026-10-25 left: a message over `WHOLE_LIMIT` (10 MiB) is downloaded as its text parts, which needs its BODYSTRUCTURE, and when imap-proto couldn't read that (issue #20's kind, or one nested deeper than 20), the download ended the connection, was tried once more on a new one, failed the same way, and every large message left in the batch was answered "offline". Asking again repeated it.

- **Decision:** a large message's BODYSTRUCTURE is asked for one message per round trip (before, one FETCH for all the large messages of the batch), so one that can't be read names its message (`BodyFetchError::Structure`). The account's download worker keeps such messages in memory, connects again, and fetches them whole (`BODY.PEEK[]`) from then on, attachments included; the rest of the batch goes on as before. A reconnect for this doesn't count as the batch's one retry, and each one adds a message to the set, so it ends. The worker logs a warn with the folder's and the message's store ids, nothing of the reply.
- **Consequence:** one extra round trip for each large message, small beside its download. A message whose structure can't be read costs one reconnect and is downloaded in full, and only when the user opens it, since the prefetch takes messages up to `WHOLE_LIMIT` only. The set goes with the worker (it retires after `body_linger` idle) and with a restart; a message already stored isn't asked for again. Flag fetches, LIST and STATUS still have no fallback. Two tests hold it: `a_large_message_whose_structure_cant_be_read_comes_whole_on_the_next_connection` (`engine/src/imap/bodies/tests.rs`) and `a_large_message_whose_structure_cant_be_read_comes_whole_after_one_reconnect` (`engine/tests/bodies.rs`, through the service; without the worker's fallback the two large messages after the unreadable one end as `Other`).

### ADR-006 amendment — every IMAP command held to a budget (2026-10-27)

Built on the user's "Yes, start with I5: a per-command budget in raw::finish, with tests. Commit locally, no push." (2026-10-27), from a check of IMAP reading on 2026-10-25 for the kind of fault found in lettre's SMTP reading.

- **Found:** the raw layer read a command's responses until its tagged completion with only the 60 s limit on each response, and the callers collect what those responses carry without a limit: a search's UIDs, flag updates, VANISHED ranges, LIST and STATUS entries, a FETCH's bodies. A server that sent well-formed responses without end, each in time, held the connection and grew Sealwax's memory until something else gave out. In a test against `uid_search` (debug build, localhost, 2026-10-25), 19 MB of `* SEARCH` lines in 10 s raised memory by 14 MB, and only the test's own limit ended it. Only the server itself can do this, after login and over TLS.
- **Decision:** every command is held to a budget: the responses it reads, its completion included, and the bytes read from the server while it runs. The connection's stream (`imap::Stream`) now wraps the TLS stream and counts what it reads; async-imap keeps each response in a buffer of at least 4 KiB, so a response's size can't be taken from there. Past either limit the command ends with `ImapError::TooLong(verb)`, "the server's reply to UID SEARCH was too long", naming the verb only. The rest of the reply is never read, so the connection is replaced: the account's actor logs a warn and connects again after its backoff.
  - `Budget::COMMAND`, for every command but body FETCHes: 2,000,000 responses and 256 MiB. The largest honest answer is a full flag scan, about a million responses and 100 MB for a folder of a million messages (estimated from the responses' form, not measured on a real server).
  - `Budget::BODIES`, for FETCHes of bodies, attachments and originals (`bodies::uid_fetch`): 1 GiB, above the 512 MiB async-imap reads in one response, so no download that worked before is cut.
  - Pipelined commands share one budget, and an APPEND's responses before and after its literal count as one command.
- **Consequence:** what a hostile server can make Sealwax hold for one command is bounded, not small: in the worst case a caller keeps a few times the bytes it read (a folder list's entry takes more memory than its line). A folder whose honest flag scan passes the budget, beyond about two million messages, can't be synced and reconnects at every pass; none is known. A response is counted once it has been read whole, so one very long response is still bounded only by async-imap's own limit. Five tests hold it (`engine/src/imap/raw.rs`): endless short responses stop at the response limit, endless long ones at the byte limit with no more UIDs collected than its bytes hold, an answer at the limit is read whole and one response more is not, two pipelined commands share one budget, and the budgets hold the largest honest answers. With the check turned off, the first two hang and the next two fail (checked 2026-10-27).

### ADR-006 amendment — async-imap vendored: a literal's buffer grows with its data (2026-10-27)

Built on the user's "Yes, start on I2: bound the literal-size allocation, with tests. Commit locally, no push." (2026-10-27), from the same check of IMAP reading on 2026-10-25.

- **Found:** async-imap 0.12.0 sizes its read buffer from a literal's announced size as soon as the line announcing it is read, and zero-fills it, before any of the literal arrives. In a probe program (release, this machine, 2026-10-25), one 31-byte line, `* 1 FETCH (BODY[] {536000000}`, made 515 MiB resident, held while the read waited (60 s in Sealwax); a size over 512 MiB, async-imap's limit for one response, was refused at once. Up to three connections an account. async-imap reads the greeting the same way, so on a STARTTLS port (143) anyone on the network path could also send such a line in place of the greeting, before the connection is encrypted, and have it held until the connect's 30 s ran out (read from the code, not tried). It is known upstream: [chatmail/async-imap#141](https://github.com/chatmail/async-imap/pull/141) (closed) and [#148](https://github.com/chatmail/async-imap/pull/148) (open) are about bounding literal reads; no release has a fix.
- **Decision:** Sealwax builds with async-imap 0.12.0 vendored in `vendor/async-imap/` through `[patch.crates-io]` (the workspace and `fuzz/`), the published crate with one change of Sealwax's own in `Buffer::ensure_capacity`: the buffer grows only once it is full, by at most its own size at a time towards the size still needed, so it holds at most twice what has arrived. #148's approach, a configurable limit and a reader that keeps only a body's beginning, changes async-imap's interface and isn't merged; the patch is small enough to check by `diff` and to drop once a release fixes it. [vendor/README.md](../vendor/README.md) says how to check the copy and how to drop it.
- **Consequence:** async-imap is no longer updated by `cargo update`, and a build shows its four deprecation warnings. An honest literal costs about log₂ of its size reallocations instead of one (copies of at most twice its size in all). A literal over 512 MiB is refused once that much has arrived instead of at once. Together with the per-command budget above, a server can make one command hold at most a few times what it actually sent. Tests: `a_literals_announced_size_isnt_allocated_before_its_data` (`engine/tests/literal_size.rs`, a counting allocator in a test binary of its own: a 400 MB literal of which 1 MiB arrives, the connection then cut) allocates 2.1 MB, and 399 MB with the published async-imap; `a_literal_that_arrives_in_pieces_comes_whole` (`engine/src/imap/raw.rs`, 1 MiB in 1,000-byte writes); async-imap's own tests with the change (74 passed with `runtime-tokio`).

### ADR-006 amendment — POP3: RETR held to LIST's size, a listing to a size and a pace (2026-10-27)

Built on the user's "Yes, do the POP3 hardening from the IMAP check (RETR bounded by LIST's size, a cap on a listing's total size, a deadline for listings), with tests. Commit locally, no push." (2026-10-27). The check of 2026-10-25 found POP3's reading bounded line by line, with three loose ends (read from the code, not measured): RETR took up to 100 MiB whatever LIST had said; a UIDL listing of a million lines of 1 KiB could hold a few hundred MB; and a listing had no deadline for the whole, so a server sending a line a minute held the session.

- **RETR:** at most twice LIST's size plus 64 KiB (`retr_limit`), and never more than 100 MiB as before. Twice, because a server that counts each line end as one octet is short by up to half; 64 KiB for a header a server may add as it sends. More is "too large", as a message over 100 MiB was: the session closes, and on the next one the message comes as its header from TOP and stays on the server. The deadline is unchanged (60 s plus LIST's size at 16 KiB/s).
- **A listing** (UIDL or LIST, the setup's UIDL check included): at most 128 MiB in all (`MAX_LISTING`; a million messages with RFC 1939's 70-character UIDLs take about 80 MB), besides the million lines of 1 KiB each as before; more is a protocol error, "reply too long", which closes the session. And a deadline that moves with what came: 60 s from the `+OK`, and one second more for each KiB read, so a listing must keep up at least 1 KiB/s after its first minute. RETR's 16 KiB/s would be too strict, as a server may work out UIDLs while it lists them. CAPA's reply is held to 256 lines and 256 KiB, inside the connect's 30 s.
- **Consequence:** a server that reports sizes less than half the truth gets its larger messages as headers only, left on the server; none is known. A listing that takes longer than 60 s plus a second a KiB fails the pass with a timeout and is tried again after the backoff. Tests: `retr_may_send_up_to_twice_list_s_size_and_no_more`, `a_listing_too_long_in_all_is_refused` and `a_listing_that_trickles_ends_at_its_deadline` (`engine/tests/pop3.rs`, scripted TLS servers), `a_listing_has_until_its_deadline_for_the_octets_read` and the octets case in `lines_and_status_lines_have_limits` (`engine/src/pop3/wire.rs`), and the two rules' arithmetic (`session.rs`). With the three checks turned off, the three scripted tests fail (checked 2026-10-27).

### ADR-006 amendment — an IDLE the server refuses is an error, not a panic (2026-10-27)

Built on the user's "Yes, check what #151's IDLE panic does to a Sealwax account, then fix it in vendor/async-imap with a test, and check items 2 and 3 against raw.rs. Commit locally, no push." (2026-10-27), after [chatmail/async-imap#151](https://github.com/chatmail/async-imap/issues/151) (public, 2026-10-26).

- **Found:** async-imap 0.12.0's `Handle::init` reads the text of a tagged `BAD` to IDLE with `unwrap()`, so a server answering IDLE with a bare `BAD`, which RFC 3501 allows, panics (#151, item 1). Sealwax starts every IDLE through it (`engine/src/imap/idle.rs`). Against the fake IMAP server with every IDLE refused that way (a probe test, not kept; account passes every 2 s, INBOX polled every 1 s): the IDLE connection panicked each time it started, the actor caught it and started it again after the next account pass, with a new login each time; the account stayed synced and new mail came by the INBOX poll, 1.0 s after it arrived. So with the defaults a hostile or broken server costs push mail (new mail within the 60 s poll instead of at once), a login every account pass (2 minutes) and a panic report on stderr; no crash, nothing lost. A tagged `NO` to IDLE was passed over and waited out until Sealwax's 30 s timeout.
- **Decision:** a second change in the vendored async-imap ([vendor/README.md](../vendor/README.md)): a tagged `BAD` or `NO` to IDLE ends `init` in the error a `BAD` with text gave (an I/O error, "connection refused"), with "IDLE refused" when the server gave no text. #151 suggests the same. Its items 2 and 3, a tagged `NO` or `BAD` dropped by async-imap's stream-returning commands (`fetch`, `uid_store`, `list` and the like) and a lost connection read as the end of their stream, don't reach Sealwax: it calls none of those; its own reading (`raw.rs`) checks every tagged completion, so a refusal after data is that command's error, and the end of the stream before the completion is a lost connection. async-imap's `check_done_ok`, which Sealwax uses for CAPABILITY before login, STARTTLS, login and IDLE's DONE, does the same.
- **Consequence:** a refused IDLE now ends the IDLE connection as a lost one: it connects again after the backoff (at once the first time, then from 1 s doubling to 5 minutes), and its pass at each start brings INBOX up to date. While it waits, INBOX isn't polled every 60 s as it was after the panic (the actor counts the IDLE connection as running), so against a server that refuses every IDLE, new mail comes with the account pass, every 2 minutes; one refusal now costs a reconnect instead of push mail until the next account pass. Tests: `an_idle_the_server_refuses_ends_in_an_error_at_once` (`engine/tests/newmail.rs`, the fake server; a bare `BAD`, a `BAD` with text, a bare `NO`, a `NO` with a code; each an error within 5 s) panics with the published `idle.rs`, and with only the `NO` left unchanged takes 30 s and fails; `idle_refused` (async-imap's own tests, `src/client.rs`) panics with the published `idle.rs`; `an_answer_is_whole_only_at_a_tagged_ok` (`engine/src/imap/raw.rs`: data, then a `NO` with a code, a bare `BAD`, or a cut) fails when `raw.rs` reads a `NO` as success.

### ADR-006 amendment — INBOX polled while the IDLE connection waits, and its count starts over after a good run (2026-10-28)

Built on the user's "Yes, fix the IDLE follow-up: reset the failure count after a good IDLE run and keep polling Inbox while IDLE backs off, with tests. Commit locally, no push." (2026-10-28): the two things the amendment above left as they were.

- **Found:** the actor counted INBOX as the IDLE connection's whenever its task ran, also while it waited out a backoff, so INBOX wasn't polled then; against a server that refuses every IDLE, new mail came with the account pass, every 2 minutes. And the IDLE connection's count of failures started over only on `Reconnect`, so each loss since the account started made the next wait longer, also after hours of IDLE that worked: against the fake server (backoff 2 s), a second close of an IDLE connection that had run 2.3 s was made again after 1.3 s, where the first was made again at once.
- **Decision:** the IDLE connection tells the command connection while it waits to try again (a backoff, or a refused login that holds it until `Reconnect`). Meanwhile the command connection treats INBOX as on a server without IDLE: it polls it every `inbox_poll` (60 s) and syncs it in the account pass; it wakes when the IDLE connection starts or stops waiting, so the first poll comes at once. And an IDLE connection that ran longer than `backoff_max` (5 minutes) starts its count over when it's lost, as `supervise` does with an actor's panics, so it's made again at once, as after a first loss. A good pass alone doesn't start the count over: a connection whose IDLE is refused makes one before every refusal, and would then reconnect at once forever. With the 5-minute bound, a server can make the IDLE connection reconnect at once at most once every 5 minutes.
- **Consequence:** against a server that refuses every IDLE, INBOX is polled every 60 s between the IDLE connection's attempts, which still back off to 5 minutes; while the IDLE connection logs in or makes its first new attempt at once, INBOX stays its. A connection lost after a good run costs one reconnect at once. Tests (`engine/tests/actor.rs`, the fake server): `inbox_is_polled_while_the_idle_connection_waits_to_try_again` (IDLE refused twice, backoff 30 s, INBOX polled every 300 ms: new mail arrives without the IDLE connection; after `Reconnect` IDLE runs and the polls stop) fails when the IDLE connection never says it waits, when the command connection isn't woken by it, and when it's never told the wait is over; `an_idle_connection_that_ran_well_is_made_again_at_once_every_time` (backoff 2 s, three closes after 2.3 s of IDLE each, each made again within 500 ms) fails without the new start of the count.

### ADR-006 amendment — imap-proto reads Proton Mail Bridge's BODYSTRUCTUREs (2026-11-03)

**Status:** Accepted — the owner's word, 2026-11-03 ("Please go ahead with your suggestions": take [PR #28](https://github.com/PixDevsApps/sealwax/pull/28) by @chrisonline into 1.1.5).

**Found** (the PR): Proton Mail Bridge breaks RFC 3501's grammar three ways in BODYSTRUCTURE: `()` for a disposition without parameters, no space between a `message/rfc822` part's envelope and its body, and JSON-style escapes (`\u00ad`) in quoted file names. imap-proto refused the whole FETCH reply, so on a Bridge account every batch holding such a message took the fallback of the amendment of 2026-10-22: one failed FETCH first, no attachment clip, and a large message downloaded whole instead of its text parts. The replies are the PR's; they were not seen on a Bridge here.

**Decision:** the vendored imap-proto accepts all three (`vendor/README.md`), each marked "Sealwax's change" with a test: `()` is no parameters, the space is optional, and a backslash followed by any TEXT-CHAR is kept as written (not a line break). Each only accepts input that was refused before, so grammatical replies parse exactly as before, and the nesting limits of the amendment of 2026-10-25 are unchanged.

**Consequence:** the vendored copy now carries changes no upstream has, so dropping it needs an imap-proto release that takes them too; upstream's `main` unescapes quoted strings and refuses other escapes, so the third change would have to be made there again. A name with such an escape would show as written, but Sealwax uses a BODYSTRUCTURE only for what kinds of parts a message has.

### ADR-006 amendment — ESEARCH read as SEARCH (2026-11-03)

**Status:** Accepted — the owner's word, 2026-11-03 (the sign-off page, item 9: "IMAP4rev2-only servers' ESEARCH replies").

**Found:** a server that speaks only IMAP4rev2 (RFC 9051) answers every SEARCH with ESEARCH, which imap-proto 0.17.0 doesn't parse, so every `UID SEARCH` Sealwax sends was a reply it couldn't read and no folder synced (a P2 follow-up since M3).

**Decision:** the vendored imap-proto reads ESEARCH as the `MailboxDatum::Search` it answers (`vendor/README.md`, the fourth change): ALL's sequence set expanded into UIDs, MIN, MAX, COUNT and MODSEQ passed over, and an ALL standing for more than 10,000,000 numbers refused. Sealwax doesn't send `ENABLE IMAP4rev2` or `RETURN` options; it reads what such a server sends unasked. The engine is unchanged.

**Consequence:** one more change that an imap-proto release would have to carry before the copy can go. A folder of more than 10 million UIDs in one ALL can't sync on such a server (none is known). Test: `esearch_replies_sync_on_every_flavour` (`engine/tests/sync.rs`, the fake server answering with ESEARCH on all three flavours: first sync, new mail and an expunge); before the change it failed with "the server's reply to UID SEARCH couldn't be read".

### ADR-006 amendment — async-imap frames a response before parsing it, and its parse errors hold no response (2026-11-03)

**Status:** Accepted — the owner's word, 2026-11-03 (the sign-off page: "Build it now (local branch)", and "1.1.7 on 11 Nov + GHSA"; then "1.1.7 now, without it", and on 2026-11-05 1.1.8 and 1.1.9 without it, on 2026-11-07 1.2.0 (issue #29) and on 2026-11-09 1.2.1 (issue #31) without it, so it ships in 1.2.2), from the check of IMAP reading on 2026-10-25. Reported privately to async-imap's maintainers on 2026-10-28, with 11 November 2026 as the date after which it may be made public.

**Found:** in async-imap 0.12.0, `ImapStream::decode` parsed the whole buffer after every read, and a full buffer grew 4 KiB at a time, so a read brought at most 4 KiB: a long response without literals was parsed about once per 4 KiB, each time from its start, in time growing with the square of its size. In a release build on this machine (1.1.6's vendored copy, 2026-11-03), a 4 MB FLAGS response took 12.2 s and a 4 MB SEARCH result 8.1 s, however the server wrote them. A server could send one after another, and anyone on the network path could before STARTTLS. Separately, a response imap-proto couldn't read made an error holding the buffer twice over (nom's input as numbers, then the text): 80,000,234 bytes for a 10 MB literal followed by one wrong byte.

**Decision:** the vendored copy (`vendor/README.md`) frames each response before parsing it: a `Framing` looks at each new byte once for a line end that doesn't announce a literal, passes over literals, and imap-proto parses the response once, when it is whole; a first line ending like a literal announcement is parsed alone once, since only a status's text can end that way; until a response's end has come it is test-parsed each time it has doubled, so bytes imap-proto refuses still fail at once (a greeting nested too deep, before its line end). A full buffer with no size known doubles. A parsed response takes its bytes out of the buffer without a copy. A parse error says only the parser's error kind, where it stopped and the response's size. Upstream has no fix, so the patch is Sealwax's own, kept small enough to check by `diff`; we offered it to async-imap.

**Consequence:** the same responses take 55 ms and 37 ms, the bad literal's error 63 bytes. Each byte is looked at once by the framing and parsed once (twice for a FETCH's first line), plus test parses of at most about twice the response's size, and an honest large reply costs about log₂ of its size buffer growths. The error no longer shows the server's text, which Sealwax never logged (`ImapError::reading` still tells an unreadable reply by " during parsing of "). Tests: in the vendored crate, a 1 MB FLAGS response arriving in 1 KiB pieces is parsed once, responses with literals split at every size, 200 random mixes compared with imap-proto reading them whole, and the error's size; in the engine, `a_long_reply_without_literals_is_read_at_once` (`engine/tests/long_reply.rs`, a 2 MB reply through the fake server: 0.70 s, 67 s with 1.1.6's copy), and `a_greeting_nested_too_deep_is_unreadable_not_a_crash` still fails at once.

### ADR-006 amendment — a refused login that blames something passing is tried again (2026-12-17)

**Decision:** a server that refuses a login for a moment's reason (too many connections, a throttle, a fault of its own) no longer counts as refusing the password. RFC 5530's `[LIMIT]` and `[INUSE]`, and words for a limit, are `Busy`; `[UNAVAILABLE]`, `[SERVERBUG]` and words for a fault are `Other`. Both show the account offline, and it tries again by itself; a `Busy` one waits from the first time instead of trying again at once, and no new access token is asked for. POP3 and a `535` without `5.7.8` from SMTP read the same words (`engine/src/refusal.rs`).

**Kept:** a login the server did refuse is never sent again by itself. `[AUTHENTICATIONFAILED]`, `[AUTHORIZATIONFAILED]`, `[EXPIRED]`, POP3's `[AUTH]` and SMTP's `5.7.8` win over any words, words that blame the login ("invalid", "incorrect", "wrong") win over "try again later", and a refusal that says nothing known is still a wrong password. The login check makes at most two attempts, and one when the server wants a pause. The words are providers' as documented or remembered; none was checked against a provider.

### ADR-006 amendment — one message's or one folder's refusal stops nothing else (2026-12-17)

**Decision, messages:** a NO to a header FETCH keeps the messages that came with it. The rest is asked for again, in halves when nothing came, down to single messages, and then without BODYSTRUCTURE. A message still refused alone is left out, as an unreadable one is, but for an hour only, since the refusal may pass; it is also asked for after a restart. When nothing but refusals came, the first two passes fail instead, so a server's bad moment hides no new mail. Eight refusals in a row end the asking: the server is refusing more than single messages. The List-Unsubscribe backfill keeps what came and goes on.

**Decision, folders:** an account pass goes on with the next folder after a BAD or a NO. A connection that breaks still ends the pass, but a folder that breaks it twice in a row without getting any further sits out the next 1, 2, then 4 passes (`imap::Failing`), so the folders after it sync and IDLE starts. Opening the folder, Refresh and `Reconnect` try it at once. *2026-12-17 (the user):* three failed passes in a row show the account as partly synced, no longer as offline: it is connected, its other folders sync, and folder actions stay available. The banner offers Try Again, which does what Refresh does, and the account is synced again as soon as the folder passes. Account passes that fail as a whole still show it offline.

**Counting:** a message left out at or above a folder's floor is neither stored nor older mail. The server's count from STATUS is taken without it, and STATUS never raises the older-mail count of a folder that syncs: more messages than the store knows of are for the folder's pass to find, also after a restart. In one that syncs only while it is open (All Mail), STATUS raises it for new mail alone, when the server's UIDNEXT has moved. Once the hour is over the folder's next pass compares the UIDs whatever the counts say, since an older message may have gone meanwhile. A left-out message below the floor is part of the older mail, so Load Older Mail gets past it. A STATUS the server answers BAD for costs only that folder's STATUS; a name no command can hold (one with a line break) costs that folder's mail and no other's. A new UIDVALIDITY forgets what was left out.

**Status:** a folder that failed three passes in a row, or five account passes in a row (a refused LIST, a full disk; POP3 passes too), show the account as `Offline(Other)`, the existing status, while everything else goes on; the next pass that gets through clears it. A folder answered `[NONEXISTENT]` or `[NOPERM]` doesn't count. Nor does one other than INBOX that is listed but has never opened: some servers list folders without mail and answer them with a bare NO for good. The price is that an account with one such folder reads "offline" though the rest of it syncs.

## ADR-007 — SMTP, MIME and privacy defaults (2026-10-04)

**Status:** Proposed. S7 confirms the output in Gmail web, Outlook web and Thunderbird.

**Decision:**
- lettre 0.11 with `default-features = false` and `smtp-transport`, `tokio1-rustls`, `rustls-platform-verifier`, `ring` (`aws-lc-rs` since [ADR-034](#adr-034--tls-crypto-from-aws-lc-rs-with-post-quantum-key-exchange-2026-12-04)); `relay()` for port 465, `starttls_relay()` (Required) for 587; `hello_name` is the literal 127.0.0.1. On an XOAUTH2 failure, refresh the token and retry once (lettre doesn't answer the error challenge).
- mail-builder 1.0 with `default-features = false` (no `gethostname`); the MIME tree is built by hand as `mixed{alternative{text, related{html, inline…}}, attachments}`, because its shortcut API puts inline parts in multipart/mixed.
- Message-IDs are ours, using the sender's domain. **The transmitted copy never carries a Bcc header.**
- mail-parser 0.11 with `full_encoding` (CJK charsets), vendored since 1.9.1 with one correction that its 1.0 has too ([vendor/README.md](../vendor/README.md)); format=flowed (RFC 3676) decoded by our own code in domain.

**Consequence:** no hostname in Message-ID, EHLO or Received headers. Certificate pinning for SMTP isn't possible with lettre (TlsParameters takes no custom rustls config), so pinned exceptions (Proton Bridge) wait for 1.x.

### ADR-007 amendment — S7 results (2026-10-04)

S7 confirms the MIME side: 12 messages round-trip through mail-parser (structure, both text parts, inline-image links, attachment names, decoded headers); no Bcc header in the transmitted copy; 0 hostname hits in any output. Additions:

- The Sent copy is the transmitted bytes plus one `Bcc:` field.
- A message with only Bcc recipients gets `To: "undisclosed-recipients":;`.
- Text attachments set `charset=utf-8` explicitly: mail-builder drops its default once a part has other parameters.
- File names use RFC 2231 `filename*` plus an RFC 2047 `name=` for older clients.
- Message-ID domains go through an IDN (punycode) converter in the domain crate.
- `Date:` stays in UTC (mail-builder's choice), which also keeps the sender's time zone private.

Interop in Gmail web, Outlook web and Thunderbird is still pending test accounts and sending approval; the samples are in `spikes/s7-composer/fixtures/`.

### ADR-007 amendment — the SMTP login check (M2, 2026-10-05)

Built in M2.
- lettre speaks SMTP over a socket from `engine::net` (keepalive; DNS and connect failures told apart). Implicit TLS uses the same rustls configuration as IMAP and is handed to `connect_with_transport`; STARTTLS uses lettre's `TlsParameters` from the same trust (the platform verifier, or exactly the testbed CA with `CertificateStore::None`).
- `hello_name` is `ClientId::Ipv4(127.0.0.1)`, sent as `EHLO [127.0.0.1]` (the RFC 5321 address literal).
- A refused login drops the connection rather than lettre's `abort()`, which waits for QUIT's reply without a timeout; QUIT after success waits 2 s at most. lettre's error displays include server replies, so they are never logged.

### ADR-007 amendment — interop checked on the testbed (M6 start, 2026-10-06)

**Status:** user decision at M6's start ("Mailpit + your test (Recommended)", 2026-10-06). S7's interop check, rendering Sealwax's mail in Gmail web, Outlook web and Thunderbird, needed test accounts and send approvals; real accounts became the user's own test once the app is finished (2026-10-05), and Thunderbird isn't installed here. So M6's exit criterion is met on the testbed: every message Sealwax sends in the testbed suites is caught by Mailpit (or delivered by Stalwart's submission port), round-tripped through mail-parser, and scanned for a Bcc header and the host name. Rendering in the three clients moves to the user's own test (a P1 follow-up).

### ADR-007 amendment — the MIME builder and submission as built (M6, 2026-10-06)

Built in M6.
- **The builder** (`domain::compose::mime`, from S7): three copies of a draft: the transmitted copy (never a Bcc header; `To: "undisclosed-recipients":;` when only Bcc), the Sent copy (the transmitted bytes plus one `Bcc:` field), and the Drafts folder's copy (Bcc kept). The envelope lists To, Cc and Bcc once each, in ASCII; international domains go as punycode, non-ASCII local parts are refused (no SMTPUTF8 in 1.0). The Message-ID is the draft's, made from 128 random bits on the From's domain, and the builder refuses one on another domain, so a change of sender to another domain makes a new one. No User-Agent, X-Mailer, Sender or Received field; `Date:` in UTC. Replies carry In-Reply-To and up to 20 References (the root and the 19 most recent); forwards carry neither. `estimate` gives the encoded size for the SIZE check without reading the parts.
- **Submission** (`engine::smtp::submit`): two steps, MAIL FROM and every RCPT TO, then (after the store's durable start, ADR-015) DATA; Sealwax answers XOAUTH2 itself (lettre can't answer the error challenge) and refreshes a refused token once; EHLO SIZE is checked before MAIL and sent as `SIZE=`. One refused recipient refuses the whole send (RSET, nothing sent). Every reply is definite; a connection lost before the message's bytes go out is retried, one lost while they go out or before the reply to their end is uncertain.
- **APPEND** (`engine::imap::write::append`) takes the folder's mark first; a retry reads the Message-IDs from the mark up (S1: Stalwart never matches `SEARCH HEADER Message-ID`) and appends only what isn't there; a draft's new revision is appended before the old copy is removed (left `\Deleted` without UIDPLUS).
- **Measured on the testbed:** 240 cut APPENDs on three servers, 0 duplicates, 0 lost; S7's six fixtures arrived byte for byte at Stalwart (14 deliveries) and Mailpit (6).

### ADR-007 amendment — the STARTTLS stream (M9, 2026-10-07)

M9's security review found STARTTLS response injection in submission: lettre 0.11.23 upgrades the stream beneath its own read buffer, so bytes a man in the middle sent right after STARTTLS's `220` were read after the handshake as the server's answers (the scripted test's login check passed while every reply was read one step behind; the password still went over TLS to the real server only). Sealwax now hands lettre a plaintext stream of its own (`engine::smtp::Plain`) that gives at most one line per read until the handshake starts and fails the handshake if anything was read ahead; the login check then fails with `NoTls` and nothing goes over TLS. IMAP and POP3 were already safe (an IMAP injection test added). Checked against scripted servers on the branch; the testbed's STARTTLS servers after the merge.

### ADR-007 amendment — a pinned certificate for a server on this computer (2026-10-13)

**Status:** Accepted — the user's word, 2026-10-13 ("Build it for 0.4.8, loopback only"), on issue [#9](https://github.com/PixDevsApps/sealwax/issues/9) ([ADR-013 amendment](#adr-013-amendment--pinned-certificates-for-servers-on-this-computer-into-10-2026-10-13)).

**Decision:** a server on this computer can be trusted with exactly one certificate that the system doesn't trust, such as Proton Mail Bridge's self-signed one. rustls refuses Bridge's certificate even as the only trusted root, because it is marked as a CA (`CaUsedAsEndEntity`), so it is pinned by its SHA-256 instead.
- **Where:** `certificate = "AB:CD:…"` on `[account.imap]`, `[account.pop3]` or `[account.smtp]` in `accounts.toml` (`Endpoint::certificate`). The file refuses it on a host that isn't `localhost`, an address in 127.0.0.0/8 or `::1`, and the engine honours it only on such a host (`Endpoint::pinned`).
- **The check:** the TCP connection must reach a loopback address, whatever the name resolved to. Then `engine::net::pinned` accepts the certificate whose DER bytes have that SHA-256, and no other. The handshake's signature is still checked against its key; its name, dates and CA flag are not, since the user chose that certificate. IMAP, POP3 and SMTP with TLS from the first byte use this verifier. lettre takes no verifier of Sealwax's for STARTTLS, so a pinned SMTP server's STARTTLS uses lettre's `dangerous_accept_invalid_certs`, which still checks the handshake's signature. Sealwax then compares lettre's `peer_certificate` with the pin before sending anything but EHLO, and drops the connection on a mismatch. The vendored lettre is unchanged.
- **Trusting one:** when the assistant's check fails with `Certificate` on a server on this computer, the app sends `Command::ReadCertificate`. The engine connects, runs STARTTLS's plaintext half if the server uses it (CAPABILITY, STLS, or `EHLO [127.0.0.1]`; no login), notes the certificate the server shows and ends the handshake there. It answers with `Event::CertificateRead`. The assistant shows the fingerprint with **Trust and Sign In** and **Don't Trust**. Trusting checks again with the certificate pinned; the same certificate on another port of the same host (Bridge's SMTP) is trusted without asking again. The account is saved with its pins.
- **Proton:** its preset is now Bridge, 127.0.0.1:1143 and 1025 with STARTTLS and the address as username, as Proton's own autoconfig says (fetched 2026-10-13 with a dummy address). It replaces the "works only through its Bridge" dead end, and `UnsupportedReason::BridgeOnly` is gone. The password step says "Bridge password" and links to Proton's Bridge page.
- **A changed certificate** (Bridge reinstalled, say) stops the account with the certificate banner, whose Details say how to put the new fingerprint in `accounts.toml`. Trusting a new certificate from the banner is a follow-up.

**Consequence:** the original Consequence's "pinned exceptions wait for 1.x" no longer holds for servers on this computer. A server elsewhere still needs a certificate the system trusts.

### ADR-007 amendment — the text part of deeply nested HTML (M9, 2026-10-07)

The plain part is html2text's text of the HTML, rendered from a tree at most 1,024 levels deep; HTML whose tags nest deeper than 512 levels (WebKit's parser limit), counted in one pass with html5ever's tokenizer (`domain::html_depth`), gets mail-parser's one-pass text instead. html2text dropped an unfinished render tree recursively and overflowed a 2 MiB thread on 14,563 nested lists, which aborted Sealwax while it built a reply (found by M9's hardening, confirmed end to end by the depth branch's control run). The same rule gives the search text and the snippet (ADR-005), and the cleaner (ADR-014) leaves out start tags deeper than 512, keeping their content. Mail within the limit is converted and cleaned exactly as before (20,061 inputs compared).

### ADR-007 amendment — accounts whose address can't be sent from (2026-11-04)

**Status:** Accepted — the owner's word, 2026-11-04 ("I go with your recomendation").

**Decision:** Sealwax sends without SMTPUTF8, so an address with letters such as ö before the @ can't be a sender (`domain::address::is_sendable`). Such an address is refused where Sealwax writes an account, and read where the user wrote it:
- **The setup assistant** says so at the address step and in the manual settings ("Sealwax can't send from this address yet: before the @ it may hold only English letters, digits and symbols such as . _ + -") and goes no further; the assistant's write check (`accounts_file::check`, `AccountFault::NotSendable`) refuses the account and its identities too.
- **`accounts.toml`** still reads such an account or identity: a file with a mistake isn't applied at all, so refusing it would hide every account, and the account still gets its mail.
- **The composer** doesn't offer another account's unsendable address as From; the draft's own account's stay, so its From is always there, and Send says why the message can't go instead of failing at the server.

**Reason:** before this, the assistant accepted such an address and the user learnt only at Send, after writing the message, from a "refused" that didn't say why.

### ADR-007 amendment — a server that refuses a second EHLO (issue #38, 2026-11-16)

**Status:** Accepted — the owner's word, 2026-11-16 ("Do 1").

**Decision:** Sealwax's own EHLO after TLS, sent for SIZE, may be refused. IONOS (`smtp.ionos.de`, 465 and 587) answers it with `503 Bad sequence of commands`, which failed every send as a connection error, retried without end. A permanent (5xx) reply to it now leaves the extensions to lettre's reading of the first answer (8BITMIME and SMTPUTF8; SIZE unknown), and AUTH goes on over the same connection: IONOS evaluates AUTH normally after the 503 (checked 2026-11-16 with a made-up login: 535 after one EHLO and after two). A transient (4xx) reply still fails the connection, to be retried. Without SIZE, the composer's size check has no limit, so a message too large for such a server is refused by the server's 552 at send (`SubmitError::TooLarge`).

### ADR-007 amendment — Message-IDs as UUIDs (2026-11-24)

**Decision:** a new Message-ID is a version 4 UUID in lower case (`8-4-4-4-12` hex digits, 122 random bits) on the sender's domain, in place of the 26-character base32 token. Content-IDs are unchanged.

**Reason:** Rackspace's submission relay (`secure.emailsrvr.com`) refused every message from Sealwax with `550 5.7.1 Your message has been rejected because you have been detected sending high likelyhood spam`, after accepting the envelope. The same 792-byte message, sent with curl, was refused as it was and accepted with only its Message-ID changed to a UUID; changing the From display name, the `Date:` zone or the blank line after the header changed nothing. Other clients on the same account, which write UUIDs, were accepted. Drafts made before this keep their Message-ID, so one refused before is refused again; writing it anew gets a UUID.

### ADR-007 amendment — a text attachment is a file (2026-12-17)

mail-parser decodes every `text/*` part to UTF-8, which is right for a body and wrong for a file: a CSV in Latin-1 or UTF-16 was saved, opened and forwarded with other bytes than were sent.
- **A part used as a file** (`message::part`'s `data`, a stored draft's parts, a part fetched by its section) has only its transfer encoding undone, whatever charset it names. Its size is counted the same way. Bodies are still decoded.
- **Sending:** mail-builder writes a text file's NUL, or a CR without its LF, as it is, and no server takes those. Such a file (UTF-16, old Mac line ends) goes in base64, still under its own type.

## ADR-008 — OAuth2 and secrets (2026-10-04)

**Status:** OAuth2 sign-in for Google and Microsoft in 1.0 is accepted — user decision, 2026-10-04. The mechanism is proposed; S5 is the go/no-go.

**Decision:**
- Our own PKCE + loopback (`http://127.0.0.1:<port>`) + refresh code on reqwest 0.13 (about 200 lines). The `oauth2` 5.0 crate would pull in reqwest 0.12, rand 0.8 and thiserror 1.
- Client IDs come from build-time environment variables, overridable in `config.toml`. The user registers the clients ([OAUTH-SETUP.md](OAUTH-SETUP.md)).
- XOAUTH2 for IMAP, SMTP and POP3; OAUTHBEARER where offered.
- Secrets (passwords, refresh tokens) live only in the Secret Service, through oo7 0.6 behind a `SecretStore` trait. An in-memory implementation serves headless tests and the no-keyring fallback (banner; secrets kept for the session only).
- The keyring never blocks the first frame.

**Reason:** Outlook.com accepts only OAuth for IMAP since 2024; Gmail needs OAuth or an app password. Provider policies are re-checked in S5.

**Consequence:** if Microsoft can't be registered, Outlook.com and Microsoft 365 move to 1.x. Google requires app verification before a public release; until then the app works for the owner and up to 100 test users. gnome-keyring's passwordless Default keyring on this machine stores secrets in plaintext under full-disk encryption ([SECURITY.md](SECURITY.md#known-limitations)).

### ADR-008 amendment — Sign in with Google deferred to 1.x (2026-10-04)

**Status:** Accepted — user decision, 2026-10-04: drop the Gmail integration for now, because the OAuth work is too much and most Gmail users read their mail in Google's web app.

**Decision:** "Sign in with Google" leaves 1.0 for 1.x. Microsoft sign-in stays in 1.0: Outlook.com and Microsoft 365 accept only OAuth for IMAP, so without it those accounts can't be added.

**What remains for Gmail without extra work:** a Gmail or Google Workspace account can still be added as a plain IMAP account with an app password (2-Step Verification on), through the generic path and the existing preset; the setup assistant's app-password message links to Google's page. There is no Gmail-specific work in 1.0 and no Gmail test account in the test matrix.

**Reason:** Google classes the `https://mail.google.com/` scope as restricted: a public release needs app verification with a security assessment, and in testing status refresh tokens expire after 7 days. Microsoft's registration has neither.

**Consequence:** S5 (ML-013) and ML-032 cover Microsoft only, and the user registers only the Microsoft Entra client. The Google section of OAUTH-SETUP.md is kept for 1.x; S5's code keeps its Google flow as history.

### ADR-008 amendment — S5 results: GO for Microsoft (2026-10-05)

**Status:** the mechanism is accepted on S5's evidence: our own PKCE loopback code on reqwest completes Microsoft's sign-in in the system browser, IMAP and SMTP accept XOAUTH2 on Outlook.com, and the refresh token survives a restart in the Secret Service. Outlook.com and Microsoft 365 stay in 1.0.

- **No API permissions** are configured for the delegated flow: the Outlook scopes are requested, and consented, at sign-in.
- **The XOAUTH2 username is the identity the token was issued to.** SMTP refused an alias and the mailbox's generated primary address of a Microsoft account first created with an external address, and accepted only its sign-in name; IMAP accepted the alias as well. ML-032 takes the username from the sign-in, not from the address typed into the assistant.
- **Refresh tokens rotate** on every refresh; each new one replaces the stored one.
- **The redirect** is `http://localhost:<port>` without a path; the port is ignored when matching.

### ADR-008 amendment — Microsoft sign-in in the app (ML-032, 2026-10-05)

Built on S5's code; checked live on the S5 account on 2026-10-05 ([TESTING.md](TESTING.md#ml-032-microsoft-sign-in-in-the-app--2026-10-05)).
- **Flow:** our own PKCE (S256) authorization-code flow in the system browser, at Microsoft's `common` endpoints. The redirect is `http://localhost:<port>`, with listeners on 127.0.0.1 and ::1 that ignore requests without the right state. `prompt=select_account` and no `login_hint`; 5 minutes for the browser. Scopes: `https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access openid profile`.
- **The XOAUTH2 username is the ID token's `preferred_username`**, for the sign-in's checks, `accounts.toml` and every sync. The ID token comes from the token endpoint over HTTPS with the platform verifier, which stands in for its signature (OpenID Connect Core 3.1.3.7). The engine checks its issuer against its own tenant, its audience, its expiry, and that it names a user. `tid` picks Outlook.com's or Microsoft 365's servers for a new account.
- **A sign-in checks IMAP and SMTP** with the new token before it answers, and keeps its tokens in memory for 30 minutes for the one add that names it.
- **Tokens:** refresh tokens only in the Secret Service, replaced on every rotation and on a re-sign-in. Access tokens only in memory, refreshed with 5 minutes left or once after a server refuses one. A refused refresh means "sign in again" (`OAuthRequired`); a re-sign-in must be the account's own user.
- **Errors** keep only Microsoft's AADSTS number. Consent not given (`access_denied`, `consent_required`, AADSTS 65001, 65004, 90094, 90095) is `SignInDeclined`.
- **The client ID:** `config.toml`'s, else the build's `SEALWAX_MICROSOFT_CLIENT_ID`. The engine gets it at start and through `Command::MicrosoftClient` after every change to `config.toml`; without one, sign-in is unavailable.
- **The app** opens the page with `gtk::UriLauncher`, can open it again while waiting, and cancels with `CancelSignIn`. A banner asks an account whose refresh was refused to sign in again.

### ADR-008 amendment — secrets keyed by the account key (M2, 2026-10-05)

Built in M2.
- Keyring items are keyed by the account key from `accounts.toml`.
- Adding an account stores the secret before the entry is written (the commit point); removing one deletes the secrets last. A journal of keys (`$XDG_STATE_HOME/sealwax/accounts-pending`) lets the engine delete the secret of an add that crashed before its commit point, and finish a removal that crashed or failed after its own.
- The engine opens the keyring on first use, never on the startup path. Self-tests keep secrets in memory; development builds can too, with `SEALWAX_SECRETS=memory` ([SECURITY.md](SECURITY.md#credentials)).

### ADR-008 amendment — the no-keyring banner and a password typed again (ML-048, M3, 2026-10-05)

Built in M3.
- **No keyring:** when the Secret Service doesn't answer, the engine keeps secrets in memory, as before, and tells the app once (`KeyringUnavailable`). The window's banner says passwords and sign-ins stay in memory until Sealwax quits, until dismissed for the session. The memory backend that self-tests and `SEALWAX_SECRETS=memory` choose is not a fallback and isn't reported.
- **A password typed again** (`UpdatePassword`) is checked on IMAP and then SMTP with the account's username before the account lane stores it under the account key; a refused one is never stored. The account's sync restarts after it is stored.

### ADR-008 amendment — a keyring daemon that restarts (2026-12-16)

A Secret Service session ends with its daemon, and Sealwax opened one per run: after gnome-keyring crashed and came back, no password could be read until Sealwax was restarted (`NoSession`).
- **`KeyringStore` opens the keyring again** when a call fails with any Secret Service error except a dismissed prompt, and repeats the call once. Every such error counts, because a lost session shows in different ways depending on the call. Calls that fail together share one new session, and every call is safe to repeat.
- **A failure is named:** `LoginFailure::Keyring` and `BodyError::Keyring` take the place of `Other`, so the reader and the password and sign-in steps point to the keyring instead of the mail server. The account still counts as offline and tries again by itself.

**2026-12-17, the unlock prompt:** while a call runs, `KeyringStore` also watches the Secret Service's name on the bus (`NameOwnerChanged`). A daemon that goes away with its unlock prompt open never answers the prompt, so its leaving ends the call as a lost session, which is then opened again and repeated once, as above. The prompt itself has no time limit: the user may need minutes to type the password.

### ADR-008 amendment — Google dropped (2026-10-07)

**Status:** Accepted — user decision, 2026-10-07 ("Also drop Gmail guidance"). Supersedes the amendment above's "kept for 1.x" and its "the existing preset".

**Decision:** Sign in with Google is never built (it moves from 1.x to Never). Gmail is no longer a listed provider: the autodetect preset for gmail.com, googlemail.com and Google-hosted domains and its app-password help link are removed, and the docs stop presenting Gmail as supported. A Gmail account found through the Mozilla ISPDB or typed in by hand may still connect with an app password, unsupported. The generic IMAP behaviour that also suits Gmail stays (`\All` never syncs by itself, no second Sent copy where the server keeps one, an app-password refusal recognised). OAUTH-SETUP.md's Google section goes.

**Reason:** the restricted `https://mail.google.com/` scope needs a yearly security assessment (CASA, $500–$4,500 a year by Google's support page) and verification paperwork for a public release, and in testing status sign-ins expire after 7 days for at most 100 listed users; most Gmail users read their mail in Google's own app or web version (the user, 2026-10-07).

### ADR-008 amendment — release packages carry the owner's Microsoft client ID (2026-10-09)

**Status:** Accepted — user decision, 2026-10-09: "build my client ID into the release packages", answering the lead's question whether users must register their own.

**Decision:** Sealwax's packages build in the owner's Microsoft client ID ("Sealwax (dev)", [OAUTH-SETUP.md](OAUTH-SETUP.md#as-registered-on-2026-10-05)), so Sign in with Microsoft works as installed. `tools/package-source.py` takes it from `SEALWAX_MICROSOFT_CLIENT_ID`, else from the builder's `~/.config/sealwax/config.toml` (`[oauth.microsoft] client_id`), checks it is a GUID, and writes it into the generated PKGBUILD under `.local/` only, whose `build()` exports it for `option_env!`; `--no-client-id` leaves it out, and the script says which source it used without printing the ID. The ID is never committed: the repository's `PKGBUILD.in` holds a placeholder. `config.toml`'s `client_id` still wins over the built-in one. Builds from source without one still say "Microsoft sign-in isn't available in this build of Sealwax yet." The ID is a public client's (PKCE, no secret); the protection is Microsoft's sign-in page. Work accounts in other organizations may still need their admin's consent until the publisher is verified (an open follow-up).

### ADR-008 amendment — Gmail with an app password documented (2026-10-11)

**Status:** Accepted — user decision, 2026-10-11: "make a proper guide, with screenshots of the process, so non-technical user can do it as well", after the owner added their own Gmail account with an app password ("That gmail sign in on Sealwax worked perfect") and answered [issue #1](https://github.com/PixDevsApps/sealwax/issues/1), "Gmail support". Supersedes the amendment of 2026-10-07's "the docs stop presenting Gmail as supported" and ADR-013's amendment's "1.0's app-password guidance no longer names Gmail".

**Decision:** [GMAIL.md](GMAIL.md) shows, with pictures, how to turn on 2-Step Verification, make an app password and add a Gmail account; README, INSTALL, the user guide and the release notes point to it instead of saying Gmail isn't supported. The Sealwax pictures come from a self-test (`tests/selftest/preview-gmail-guide.sealwax-test`, its fictional `gmail` detection as the ISPDB gives it), the Google pictures from the owner's browser, cropped to leave out their picture, phone numbers and recovery address, the date on the 2-Step Verification badge removed and the app password replaced by a blurred made-up one. The app password may be pasted with the spaces Google shows: the owner's second Gmail account signed in that way the same day. Sign in with Google stays Never, and Gmail stays off the built-in provider list: the assistant finds it through the ISPDB, whose out-of-date "Turn on IMAP" note the guide says to skip.

**Reason:** the app password route works without the restricted scope's yearly assessment, and people ask for Gmail ([issue #1](https://github.com/PixDevsApps/sealwax/issues/1)).

**2026-10-11, later:** at the user's word ("yes, make the change"), the assistant leaves out an "enable IMAP" link for Gmail's hosts (`imap.gmail.com`, and any host under `gmail.com` or `googlemail.com`), from whichever source it comes, since Gmail's IMAP is always on. A Google Workspace account whose admin turned IMAP off still gets the sign-in failure's "IMAP is turned off for this account". The guide keeps its advice to skip the note for 0.4.0, and its picture shows it until the next release.

### ADR-008 amendment — the sending address after Microsoft sign-in (2026-10-11)

**Status:** Accepted — the user's word, 2026-10-11 ("build both"), on [issue #2](https://github.com/PixDevsApps/sealwax/issues/2)'s fourth suggestion: an account whose From address wasn't the Microsoft account it signed in with had every message refused.

**Decision:** When the account a Microsoft sign-in belongs to isn't the address typed (compared without case), the setup assistant asks before it saves: send from the address signed in with, which then becomes the account's address, or keep the one typed (an alias or a shared mailbox can be right). It warns and never blocks. The engine takes a finished sign-in for an add of either address (`Kept::fits`); Back lets the sign-in go (`CancelSignIn`). Signing in again for an account isn't asked.

### ADR-008 amendment — work and school accounts: explained now, the publisher verified later (2026-10-19)

The owner's decision on the sign-off sheet (2026-10-19), "Both": for 1.0, the user guide and OAUTH-SETUP.md explain what a work or school organization's IT admin must approve (the admin-consent link and the permissions Sealwax asks for), and Sealwax says, after a minute of waiting for Microsoft, that a work account may need its admin's approval. Publisher verification (the Microsoft AI Cloud Partner Program and a verified publisher domain) follows when the owner has time; it is their paperwork, not code. Issue #15 may be this case; its reporter hasn't answered.

### ADR-008 amendment — packagers may build in the project's client ID (2026-10-19)

The owner's decision on the sign-off sheet (2026-10-19): packagers of other distributions (such as the Nix recipe in issue #11) may build the project's Microsoft client ID into their packages with `SEALWAX_MICROSOFT_CLIENT_ID`, on request. It is a public client's ID and is in every release binary already; sign-ins through it count as the project's app, so the packager says where the package is published. The ID stays out of the repository. BUILD.md "Packaging" says how.

### ADR-008 amendment — POP3 accounts sign in with a password in 1.0 (2026-10-19)

The owner's decision on the sign-off sheet (2026-10-19), for M8: Sign in with Microsoft asks for IMAP's and SMTP's permissions only, and a POP3 account signs in with a password in 1.0. Microsoft accounts use IMAP.

### ADR-008 amendment — publisher verification after 1.0 (2026-10-21)

**Status:** Accepted — the owner's answer on the sign-off sheet (D20, "After 1.0"), 2026-10-21.

Verifying the publisher of the Microsoft app registration (the 2026-10-19 amendment's second half) is the owner's paperwork after 1.0.0; 1.0's release notes keep the work-account limit, and the 60-second note and the user guide stay the answer until then. Nothing in the code depends on it.

### ADR-008 amendment — an access token goes only to Microsoft's servers (2026-10-24)

**Status:** Accepted — the owner's word, 2026-10-24 ("Allow XOAUTH2 only to Microsoft hosts, make an OAuth add use the servers its token was checked on, and add a test with a foreign SMTP host"), on GHSA-vhrm-52f2-v9v3, reported privately by FieldsFury Labs.

**Problem (1.0.2 and earlier):**
- Detection picks IMAP and SMTP each from the highest-ranked source that offers one, and SRV outranks the MX-matched preset. For Microsoft 365 on a custom domain, a DNS SRV answer alone could therefore name the SMTP server while IMAP came from the Microsoft preset.
- `settings()` chose Microsoft sign-in from the IMAP host, and the server card that asks the user to confirm such a host shows only on the password step.
- The sign-in checked its token on Microsoft's preset servers. The add then stored the detected ones, so the first send gave a Microsoft access token, for IMAP and SMTP, to whoever answered that DNS query during setup.

This was confirmed by reading the code, not reproduced live.

**Decision:** Sealwax's own fix, not the reporter's diff.
- **XOAUTH2 goes only to a host under `outlook.com` or `office365.com`** (`oauth::takes_token`, the same rule that picks Microsoft sign-in). It is checked before a token is fetched or a connection made, in the sign-in's check of both servers, `log_in_with_token` (IMAP sync and body downloads) and `submit::connect_oauth` (sending). A refusal is `LoginFailure::Other`, with a log line that names the protocol, never the host.
- The one exception is a trust of only the testbed CA, which release builds can't select (`EngineOptions::from_env` reads `SEALWAX_TEST_CA` only with debug assertions) and which no real server can pass. Even then, a server with a pinned certificate never gets a token.
- **A new OAuth account takes the IMAP and SMTP servers its token was checked on** (`Kept::servers`), with IMAP as the way mail comes in, whatever the add named. Detection's servers don't matter for Microsoft accounts any more.
- A re-sign-in still checks the account's own servers, so an account stored with a foreign server by an earlier version can't send or sign in again until its servers are edited or it is added anew.

**Consequence:** a Microsoft account can't use any server outside Microsoft's two domains, not even a proxy. That's acceptable, since the token is Outlook's and no other server can take it. A clear notice for a refused server is a follow-up. Until then such an account shows as failing with "Other".

### ADR-008 amendment — a server that isn't Microsoft's says so (2026-10-26)

Built on the user's "Start item 5's small 1.0.x fixes, one commit each, as PLAN.md describes" (2026-10-26): the follow-up the amendment above left, a clear notice for a Microsoft account stored with a server that isn't Microsoft's. Such an account, saved by 1.0.2 or earlier, showed "offline" while its IMAP login was refused again and again, or its sends were retried quietly, both as `LoginFailure::Other`.

- **Decision:** the three refusals (the sign-in's check, `log_in_with_token`, `submit::connect_oauth`) are `LoginFailure::ServerNotMicrosoft`. It is a state the user must act on (`SyncStatus::NeedsSignIn`): the account's sync stops as for a refused sign-in, and its sends wait (`SubmitFailure::Account`). The app shows it as its own state, since signing in again checks the same servers: "needs adding again" with the error dot, and a banner in the error tint, "<account> must be added again", saying that a server saved for it isn't one of Microsoft's, that Sealwax gives a Microsoft sign-in only to Microsoft's servers, and to remove the account (Remove Account, in the main menu) and add it again; no button. It comes after the sign-ins. The assistant's notice for it, at a sign-in again, says the same: "This account's server isn't Microsoft's".
- **Consequence:** no account is changed by itself: the servers in `accounts.toml` stay until the user removes the account, or edits them by hand. The log line still names the protocol, never the host. Tests: `a_token_goes_to_no_smtp_server_but_microsofts` (now `ServerNotMicrosoft`, the sends waiting), the assistant's notices, and in the app the sidebar's words, the status mapping, the banner's order and its text. Not run with an account saved by 1.0.2.

## ADR-009 — Settings in files: config.toml, keys.toml, accounts.toml (2026-10-04)

**Status:** Proposed.

**Decision:** Stet's pattern: hand-editable `config.toml` and `keys.toml` under `$XDG_CONFIG_HOME/<app>/`, live-reloaded, with mistakes reported by line and column and a faulty file never applied. Mail adds `accounts.toml`, written by the setup assistant and editable by hand. None of them ever holds a secret.

**Reason:** Omarchy configures everything through files; a settings window doesn't fit (Stet ADR-013 critique M7). Account setup still needs a guided UI, so the assistant writes the file.

**Consequence:** a grep test asserts that no secret reaches any of these files.

### ADR-009 amendment — config.toml and keys.toml as built in M1 (2026-10-04)

Built in M1: `config.toml` holds `[appearance]` (`corner_radius`, `chrome_font`, `reading_font`, the theme's own types) and `[oauth.microsoft]` with `client_id` only. Microsoft's client is public, Sign in with Google is deferred, and no settings file holds a secret. `keys.toml` maps action names to key lists. Both files are:
- read with the `toml` crate's spanned tables, so every mistake carries its line and column, with a "did you mean";
- applied whole or not at all;
- reread 150 ms after a change seen on their folder and its parent;
- created with every default commented out when the palette opens a missing one.

### ADR-009 amendment — accounts.toml as built (M2, 2026-10-05)

Built in M2.
- **Format:** `[[account]]` tables with `key`, `name`, `address`, `username` (the address by default) and `auth` (`"password"` by default, or `"microsoft"`), and `[account.imap]` and `[account.smtp]` with `host`, `port` (by protocol and security when left out) and `security` (`"tls"` by default, or `"starttls"`).
- **Reading:** as `config.toml`: line and column for every mistake, "did you mean", applied whole or not at all. A field named like a password, secret or token is a mistake anywhere in the file; keys and addresses are unique; values are never quoted in messages, because the app logs them.
- **The key** is the account's stable name: 12 random lowercase base32 characters, which the engine generates when it adds an account, or a word typed by hand. It names the keyring items and the store row, so a deleted store finds its accounts again.
- **Writing:** a new entry is appended after the file's unchanged text; an entry is removed with `toml_edit`, keeping the user's comments and layout; nothing is added to a file with mistakes. Writes are atomic (0600 in a 0700 folder), follow a symbolic link to its target, and start over when the file changed during the write.
- **Hand removal detaches:** an entry removed by hand stops its account's sync and hides it from the sidebar and All Inboxes; its mail and secret stay until the entry returns or the Remove command deletes it. A hand edit never deletes data.
- **The grep test** this ADR asked for is `engine/tests/no_secret_in_files.rs`.

### ADR-009 amendment — `[storage]` in config.toml (ML-044, M3, 2026-10-05)

Built in M3: `cache_size` (a size such as `"2 GiB"` or `"500 MB"`, at least 100 MiB, or `"unlimited"`) and `prefetch_days` (0–365; 0 turns prefetching off). The defaults, 2 GiB and 14 days, are proposals for the user. The section is read like the rest of the file and sent to the engine with `Command::Storage`; a file with a mistake at startup sends the defaults.

### ADR-009 amendment — `[storage]` defaults accepted (M3 gate, 2026-10-06)

The user accepted the proposed defaults ("accept the defaults"): `cache_size = "2 GiB"` and `prefetch_days = 14`, with whole messages up to 10 MiB.

### ADR-009 amendment — signatures and identities in accounts.toml (M6, 2026-10-06)

Built in M6's phase A. `signature = """…"""` on an `[[account]]` table and `[[account.identity]]` tables (an alias: `address`, an optional `name` that defaults to the account's, an optional `signature`) are read with the file's error style (spans, did-you-mean, secrets refused, an address listed twice refused); the setup assistant writes neither. Signatures are plain text, inserted below what the user types and above the quote after a `-- ` line, at most 10,000 characters (a proposal for the gate). The default file documents both in comments.

### ADR-009 amendment — `[notifications]` and `[background]` in config.toml (M7 contract, 2026-10-06)

Two sections, read with the file's error style, following the user's decisions at M7's start ([ADR-013 amendment](#adr-013-amendment--background-mode-on-by-default-notifications-show-sender-and-subject-m7-start-2026-10-06)): `[notifications]` with `enabled` (default `true`) and `show` (`"sender-and-subject"`, the default, or `"count"`), and `[background]` with `enabled` (default `true`: closing the window keeps Sealwax running). A bare `enabled` at the top level is pointed to both sections. The default file documents them in comments.

### ADR-009 amendment — POP3 accounts in accounts.toml (M8 phase A, 2026-10-07)

Built in M8's phase A. A POP3 account has `[account.pop3]` in place of `[account.imap]`, exactly one of the two: `host`, `port` (995 for `"tls"`, 110 for `"starttls"` when left out), `security`, `leave_on_server` (default `true`) and `delete_after_days` (1–3650, only with `leave_on_server = true`; left out, mail stays on the server). Read with the file's error style (positions, did-you-mean, both tables or neither, the policy's contradictions); the assistant writes it with `leave_on_server` spelled out and offers no policy choice (the lead's recommendation, for the gate). In code, `AccountSettings::imap` became `incoming`, with `receive` saying which protocol (the M8 contract).

### ADR-009 amendment — an account's label and colour (2026-10-08)

The user's UI tweak (2026-10-08): two accounts with the same sender name had the same sidebar heading. Two optional settings on `[[account]]`: `label` (plain text, what Sealwax calls the account in the sidebar, banners and menus; left out, the address) and `color` (one of `"rose"`, `"clay"`, `"olive"`, `"sage"`, `"teal"`, `"slate"`, `"iris"`, `"mauve"`, case ignored; left out, none). `name` is now only the sender name. Read with the file's error style (an empty label, an unknown colour listing the eight, "did you mean color?" for `colour`); the setup assistant writes each only when set. The store's account row keeps the label or the address as its name (`AccountSettings::title`), updated whenever `accounts.toml` changes, so existing accounts show their address from the next start; the colour isn't stored, the app reads it from the file. The default file documents both.

### ADR-009 amendment — Edit Account writes the label and the colour (2026-10-08)

The user asked for renaming and recolouring an existing account in the app (2026-10-08, "Add the in-app rename and recolour for existing accounts"). Edit Account sends `Command::EditAccount` (key, label, colour); the engine runs it on its account lane with Add and Remove, so writes never race, and answers `Event::AccountEdited`. It sets the entry's `label` and `color` lines with `toml_edit` (`accounts_file::relabel`): a line already there is replaced in place with its comment, a new one goes after `address`, `None` takes it out, and the rest of the file stays byte for byte; a file with mistakes is refused, and the result must read back as the same accounts with only that entry's label and colour changed. The assistant now writes both after `address` too. The store's name follows with the `Accounts` the app sends once it has read the file.

### ADR-009 amendment — the window's layout in layout.toml (2026-10-08)

The user's UI tweaks (2026-10-08) let the sidebar's and the message list's borders drag and an account's folders fold away. Sealwax remembers both in `$XDG_STATE_HOME/sealwax/layout.toml` (`sidebar_width`, `list_width`, `collapsed` as account keys): state, not a setting, so it isn't among the settings files, it is read leniently (anything unknown, or a width out of range, means the default) and nothing in it is ever logged. It is written atomically (0600) by the `accounts.toml` writer as the user drags or folds, off the GTK thread, and read before the first window shows (waiting at most 150 ms). A width equal to the default isn't written. Deleting the file puts the defaults back.

### ADR-009 amendment — the sidebar comes back as the user left it (2026-10-09)

The user's word (2026-10-09): "Folders with subfolders should start at the state the user left the app when the app is closed." `layout.toml` keeps, beside the folded accounts and the folded folders (`[folded]`, by account key and the folder's whole name, written as each fold changes), the accounts whose **More folders** are open (`more_open`, by key; opening it to show the folder picked counts). A folder renamed in Sealwax takes its fold and its subfolders' along (`Layout::rename_folded`). An account without a key (fixtures, self-tests) keeps its More open or closed only while Sealwax runs.

### ADR-009 amendment — the view a new window opens on (2026-10-11)

The user's word (2026-10-11, "build #5 and #3", on [issue #5](https://github.com/PixDevsApps/sealwax/issues/5)): a new window opens on the view the last one showed. `layout.toml` keeps it as `view = "all-inboxes"` or `view = { account = "<key>", folder = "<whole name>" }`, written whenever the window shows another folder (once the file has been read, so nothing in it is lost) and moved along when the folder is renamed in Sealwax. Reopening the window while Sealwax runs in the background, and starting it again, open that view; the open thread reads it with the store and loads its first page instead of the first account's Inbox, so the start stays as fast. A view that's gone (a deleted folder, an account no settings file lists) opens the first account's Inbox, as before. Search isn't a view and isn't kept.

### ADR-009 amendment — the accounts' rules files (2026-10-09)

Each account's rules are a Sieve script in `$XDG_CONFIG_HOME/sealwax/rules/<account key>.sieve` ([ADR-020](#adr-020--folders-and-rules-sieve-run-by-sealwax-2026-10-09)), a settings file the user may edit by hand (`infrastructure::rules`): a missing file is no rules; it is read as at most 1 MiB of UTF-8 and compiled again whenever its modification time changes; it is written atomically, 0600 in a 0700 folder, through a symbolic link as `accounts.toml` is; it goes with its account. A file that can't run (unreadable, or a script that doesn't check) runs nothing and is reported once per change (`Event::RulesFailed`).

### ADR-009 amendment — a folded folder counts its subfolders' unread (2026-10-19)

The owner's decision on the sign-off sheet (2026-10-19): a folder whose subfolders are folded away shows its own unread plus theirs, at every level, as Thunderbird does; opened again, each folder shows its own. Drafts keeps its drafts count. Screen readers hear "<folder>, N unread with its subfolders" when the sum differs from its own count. All Inboxes, a folded account's heading, the rail, the list's heading, More folders and Mark Folder as Read are unchanged. The sum comes from the sidebar's model, no SQL; folding a folder rebuilds the folder list, as folding an account does, keeping the focus.

## ADR-010 — Name and app-id (2026-10-04)

**Status:** Open. The user decides during M0; it must be accepted before M0 closes, because the data paths, the D-Bus name, the keyring schema and the OAuth consent screen depend on it.

**Working values:** name "Mail", crates `email-*`, binary `email`, environment prefix `MAIL_`, app-id `io.github.pixdevsapps.Mail` (`.Devel` for debug builds).

**Rules:** `io.github.pixdevsapps.<Name>`; never `org.omarchy.*`, `TUI.*` or an `oma*` prefix; check for collisions with existing mail software and Arch packages.

### ADR-010 accepted — Sealwax (2026-10-04)

**Status:** Accepted — user decision, 2026-10-04.

**Decision:** the app is **Sealwax**. The user's brand canvas ("Sealwax Logo", a private design artifact) sets the identity:

- **Wordmark:** lowercase "sealwax" in IBM Plex Mono SemiBold, with the tagline "Email for Omarchy".
- **Seal mark:** a wax seal with an @ emblem.
- **App icon:** an envelope tile (paper or ink) with the seal; a simplified seal at 64 px and below.
- **Brand palette:** wax #B3302A, deep wax (wax mixed 38 % toward black), ink #15151C, paper #F2EADB.

The brand colours belong to the icon and wordmark only; the app's chrome keeps following the Omarchy theme (ADR-004).

| | Value |
| --- | --- |
| App-id | `io.github.pixdevsapps.Sealwax` (`io.github.pixdevsapps.Sealwax.Devel` for debug builds) |
| Binary | `sealwax` |
| Crates | `sealwax` (app), `sealwax-domain`, `sealwax-infrastructure`, `sealwax-engine`; the M0 spike crates keep their `email-spike-*` names as history |
| Environment prefix | `SEALWAX_` |
| Config, data and state folders | `$XDG_*_HOME/sealwax` |
| Keyring attribute `application` | the app-id |

**Collision check (2026-10-04):** no `sealwax` in the Arch repositories, the AUR or crates.io, and no command of that name; the nearest names are "Seal", an iPad mail app, and "Sealit", an email-encryption add-in — neither is the same name.

**Consequence:** the working names are replaced in one change once the S6 spike (running at the time of the decision) has finished, so its build isn't broken mid-run; the Notion hub and board are renamed at once; card IDs stay `ML-nnn`.

### ADR-010 amendment — the app icon is the wax seal alone (2026-10-08)

**Status:** user decision, 2026-10-08: "I only want the red Sealwax with the "@" symbol inside, it should look authentic, like it was done in the old days. No background or frame around it", and "You can also use Higgsfield if you need".

**Decision:** the app icon is a photographic red wax seal with an @ in its impression (a raised border ring and a ring of beads around it), on a transparent background: no envelope tile, no frame, no shadow. It replaces the brand canvas's envelope tile and its simplified 64 px seal.

- **Source:** generated with Higgsfield's GPT Image 2.5 (high quality, 2K, transparent background) from a written prompt (an antique hand-poured crimson seal seen from above, irregular rounded edge, a brass stamp's impression with a serif @ in relief, light from the upper left); the first of two candidates (job `5001b9d2-677b-459d-9c5e-1831a2486dbc`), trimmed to the seal and kept at 1024 px as `packaging/icons/source/sealwax-seal.png`. A procedurally drawn SVG seal was tried first and looked more like a digital emboss.
- **Files:** PNGs at 16, 24, 32, 48, 64, 128, 256 and 512 px (`tools/make-icons.py`), the sizes up to 64 px with a little more contrast and sharpening; no scalable SVG, since a photograph-lit seal can't be redrawn the same at every size and GTK would pick a scalable icon between the fixed ones. Below 32 px the @ no longer reads; the seal's shape does.
- **Unchanged:** the brand colours of the wordmark, and the chrome following the Omarchy theme (ADR-004).
- *Amended the same day (the user: "restart the shell and add the scalable SVG"):* a scalable SVG carrying the 512 px PNG joins the fixed sizes. Omarchy's shell (Quickshell, Qt) keeps the icon paths it found at its start: after the upgrade it still asked for the envelope tile's `scalable/apps/…svg`, gone, and its dock showed the "icon missing" checkerboard until the shell restarted. Its icon index also lists SVGs before PNGs and otherwise takes whichever fixed size it finds first. The SVG is at that path again and is the same picture at every size.

### ADR-010 amendment — development builds keep their own folders (2026-10-26)

Built on the user's "Start item 5's small 1.0.x fixes, one commit each, as PLAN.md describes" (2026-10-26), the P2 follow-up from 2026-10-07: the `.Devel` app-id let a debug build run beside the installed Sealwax, but both used the same folders, so a plain `cargo run` opened the real store, perhaps while the installed app had it open, and the real accounts, rules and layout.

- **Decision:** a debug build's folders are `sealwax-devel` in each XDG base directory (`$XDG_CONFIG_HOME/sealwax-devel`, and the same for data, state and cache; `xdg::DEVEL_DIR`, chosen by the app's `config::DIR_NAME` beside its app-id). Release builds keep `sealwax`. `SealwaxDirs::from_env` stays the installed app's folders, which the engine's live examples read `config.toml` from; the app takes `SealwaxDirs::named(config::DIR_NAME)`.
- **Consequence:** a debug build starts with no accounts; copying `~/.config/sealwax/` to `~/.config/sealwax-devel/` gives it the real settings, and with them the real accounts' servers ([INSTALL.md](../INSTALL.md#for-developers-build-from-source)). The self-tests and CI's smoke run use folders under a scratch root as before. A debug build's autostart entry and keyring items were already its own (the `.Devel` id).

### ADR-010 amendment — themed variants of the icon belong to Omarchy's icon sets (2026-12-04)

**Context:** [issue #51](https://github.com/PixDevsApps/sealwax/issues/51) (@Infinifar) asks for an app icon in the theme's colours, chosen automatically or by hand, with the brand icon as the fallback. Omarchy already does this for its apps: `omarchy icons set` picks *Papercraft* (the default), *Arcade* or *Original*; each theme switch fills the set's templates (`/usr/share/omarchy/icons/<set>/<Icon= name>.svg.tpl`, colours as `{{ icon_* }}` roles from `omarchy-theme-icon-palette`) and links each drawn icon once over the app's hicolor icon in `~/.local/share/icons`; `~/.config/omarchy/icons/<set>/` lays over a built-in set; *Original* brings every app's own icon back. Started at the owner's "Let's do #51 in a new thread" (2026-12-04).

**Decision:**

- **The brand colours stay with Sealwax's own icon.** The red wax seal (#B3302A wax, the amendment of 2026-10-08) is the icon Sealwax installs and the one shown under *Original* and outside Omarchy. A variant in the theme's colours is Omarchy's to draw, through its icon sets; Sealwax adds no setting or icon switching of its own, which would duplicate Omarchy's.
- **Sealwax's part is a template per set:** `io.github.pixdevsapps.Sealwax.svg.tpl` for *Papercraft* and *Arcade*, in [`contrib/omarchy-icons/`](../contrib/omarchy-icons), drawn by `tools/make-omarchy-icons.py`. Both keep the seal and its @, in each set's manner and colour roles: *Papercraft* as flat pieces each with one hard shadow (`icon_shadow`), the seal in the main colour's gradient (`icon_main` to `icon_main_end`), its pressed middle and ring of beads in shade (`icon_shadow` at 35 %), the @ pale (`icon_paper`); *Arcade* as a 16 by 16 grid of 28 unit pixels, one path of rectangles per colour, outline `icon_shadow`, wax `icon_main`, @ `icon_paper`. The wax takes the theme's main colour, as every icon in the sets does, not `icon_red`: a red seal among the others would stand out of the set that the user picked to make them alike. The rim is uneven in a few soft lobes so the seal reads as poured wax, not a disc (1Password's) or a cog.
- **How it reaches users: both** (the owner's "Do c", 2026-12-04). The templates ship in `contrib/omarchy-icons/` with a README that installs them into `~/.config/omarchy/icons/<set>/`, and they are offered to Omarchy for its built-in sets. If Omarchy takes them, the README points there and `contrib/` keeps them for older Omarchy versions.
- **Checked** (2026-12-04, this machine, Omarchy as installed): both templates filled by Omarchy's own `omarchy-theme-set-templates --icons` from ten stock themes' colours (scratch folders only, no `omarchy icons set` or theme switch on the live session), rasterised with `rsvg-convert` beside built-in neighbours (HEY, Outlook, Signed, Files, 1Password, Signal, Obsidian, Firefox) at 24, 32, 64 and 160 px, and with Qt's SVG renderer (PyQt6 QtSvg, offscreen), which Omarchy's shell draws icons with. Qt leaves out a stroke's zero-length dashes, so the papercraft beads are circles. Read in Omarchy's shell (`AppLibrary.qml`, its icon index): `~/.local/share/icons` comes before the Flatpak's export folders and SVG before PNG, so the linked icon should also win over the Flatpak's exported icon. **Not verified:** the icons in a running shell's launcher and dock; the Flatpak case; what Sealwax's own About dialog shows once the link exists.

## ADR-011 — Reading pane: approach A with hardened WebKit (2026-10-04)

**Status:** Proposed. S2 decides; approach B is the fallback.

**Decision (approach A):**
- GTK widgets draw headers, attachment cards, banners and the quick reply. Plain-text mail uses a GTK text view and no WebView.
- Each expanded HTML body gets a pooled WebView. All share one web process (`related-view`) and an ephemeral network session. Height comes from an isolated-world ResizeObserver.
- Security layers: `enable-javascript-markup = false`; the construction-time `default-content-security-policy` `default-src 'none'; img-src cid: data: https:; style-src 'unsafe-inline'; font-src cid: data:; form-action 'none'; base-uri 'none'; frame-src 'none'`; a content filter blocking http(s) until remote content is allowed; `decide-policy` blocking every navigation and opening links with `gtk::UriLauncher`; `cid:` registered as a URI scheme per view; DNS prefetching, hyperlink auditing, page cache, storage, WebGL, audio, media and developer extras (release) off.
- lol_html only feeds the dark-mode heuristic: HTML with its own colours sits on a light "paper" card; simple HTML and plain text take the theme colours.

**Alternative (B):** one WebView per conversation with sandboxed `srcdoc` iframes — fewer views, but `cid:` collisions across messages and weaker native focus and accessibility.

**Consequence:** no HTML sanitizer is needed for display; the layers above do the work. The hostile-HTML suite (25+ cases) guards them in CI.

### ADR-011 amendment — S7 findings (2026-10-04)

From the composer spike, which uses the same hardening:

- **The page's CSP does not bind isolated-world scripts' `fetch()`.** With the CSP alone, a helper `fetch()` reached the local test server; only the content filter stopped it. Rule: helper scripts fetch nothing but `blob:` URLs, and every view that runs helper scripts keeps the content filter.
- With `enable-javascript-markup = false`, no markup script or event handler ran even without the CSP.
- The `enable-dns-prefetching` and `enable-hyperlink-auditing` setters are deprecated in WebKitGTK 2.48/2.50; they stay off where they still exist, but nothing relies on them.
- Every view uses an ephemeral network session: WebKit's default session writes under `$XDG_CACHE_HOME/<prgname>` and `$XDG_DATA_HOME/<prgname>`.

### ADR-011 amendment — S2 results: approach A accepted (2026-10-04)

**Status:** Approach A is accepted on S2's evidence; approach B is rejected (its scrolling runs at WebKit's 60 Hz timer, p95 17.0 ms, missing the bar at 144 Hz; WebKit strips `srcdoc` with script markup off; no memory advantage over A rendered on the CPU). Every S2 bar passes except memory: 47 hostile cases with 0 connections, 0 TLS hellos and 0 script traces; `cid:` 158/158; 0 blank bodies of 63; scrolling p95 6.95 ms; heights 63/63 within ±1 px; open p95 17.4 ms; renders under `tools/headless.sh` in software.

The layers and the sizing change as follows (SECURITY.md carries the security rules):

1. The runtime features `LinkDNSPrefetch`, `LinkPreconnect`, `LinkPrefetch`, `LinkPreload` and `SpeculationRulesPrefetch` are off.
2. Mail's isolated world intercepts link clicks and form submits and hands the URL to Mail, which opens only absolute http(s) and mailto links after the mismatch check; `decide-policy` still blocks everything as the backstop. (As first written, WebKit connected to a clicked link's host — 3 of 47 cases — before `decide-policy` answered.)
3. The content filter blocks `.*`, then one `ignore-previous-rules` rule each re-allows `^cid:`, `^data:` and `^about:` (WebKit's filter regexes reject alternation).
4. The CSP ends with `upgrade-insecure-requests`; without it, http images never load even after the user allows remote content.
5. Reader views render with `hardware-acceleration-policy = NEVER`, as the composer does (S7).
6. Each body sits in a container whose height is exactly the reported height (a WebView's natural height is WebKit's contents size, which never drops below the current viewport).
7. The reader stylesheet adds `html,body{height:max-content!important;min-height:0!important;max-height:none!important}` (quirks-mode bodies otherwise fill the viewport and report a wrong height).
8. Height reports are followed until they settle; growth driven by viewport units is frozen, and views are capped at 16,000 px.
9. `related-view` is mandatory (4× the RSS without it).
10. Scripts-off markup stays the script defence of record (alone it stopped every script in 47 cases); the content filter stays because scripts-off makes `<noscript>` content live.

**Open:** memory. Ten tall newsletter bodies in one shared web process measured 804 MiB RSS with GPU rendering and 628 MiB on the CPU (PSS 512 / 377 MiB), against the bar of 300 MB. The bar's metric and size are the user's decision at the M0 gate; the design answer is to cap live views per conversation (only expanded bodies have views, typically one to three) and release views far off screen.

### ADR-011 amendment — memory bar decided (2026-10-04)

**Status:** Accepted — user decision at the M0 gate, 2026-10-04 ("PSS + design cap").

**Decision:** memory is judged as PSS of the whole process tree (app plus WebKit's web and network processes), so memory shared with the GPU driver and between processes is counted once, plus a separate GPU-memory budget. The reader target is sized for a typical conversation, and the number of live message views is capped: only expanded HTML bodies hold a view, views far off screen are released and re-rendered on return. The cap and the GPU budget are set from the M5 measurement (proposed starting cap: 4 expanded bodies). RSS is still recorded. The targets are in [TESTING.md](TESTING.md#performance-targets).

**Consequence:** S3's list passes its bar (133 MiB PSS against 150 MB). S2's reader bar is re-measured in M5 under the new definition and is part of M5's exit criteria.

**M1 measurement** (added 2026-10-05): the integrated app's process at the first painted rows of a 100k list is 151.7 MiB PSS, live. 37.4 MiB of it is NVIDIA's GL and Vulkan libraries and device mappings; without them it is 114.3 MiB. Whether the driver's share counts toward the UI's 150 MB or toward the GPU budget is decided in M5, with the reader measurement (user decision at the M1 gate, 2026-10-05, "Decide in M5").

### ADR-011 amendment — the reader as built in M1 (2026-10-04)

Built with every layer of the S2 amendment. Additions:
- **One engine per process:**
  - one web context and ephemeral session (cookies never accepted, TLS errors fail);
  - one compiled content filter;
  - one `cid:` handler, keyed by the requesting view;
  - every view sharing the first view's web process.

  At most 4 views are live (the memory decision's starting cap).
- **The filter is set per load:** on, unless the user allowed that message's images this session; a released view gets it back before it loads anything else.
- **A message is shown once laid out:** the next page is laid out unseen at the column's width and replaces the shown one once its height is measured (3 s at most). Height reports carry a per-load token.
- **Views are released** 3 s after the reader is hidden, and rendered again when it returns.
- **Keys:** WebKitGTK 2.52 hands unhandled keys back to GTK, so the Reader scope works from a focused message without forwarding.
- **Focus:** before a page leaves, a focus held in it moves to the next body. GTK 4.22 would otherwise move it later, from a widget no longer in the window (a Gtk-CRITICAL the reader's examples now fail on). The lead's wiring clears the reader before the window for the same reason.
- **The app's store:** the reader reads through a `MessageSource`: the app's `Mailbox`, which owns the store and closes it at shutdown, or a store of its own in examples.
- **A crashed web process** renders the message once more, then as text.
- **Started after the first frame** (added 2026-10-04, after the live startup check): the reader, and with it the engine, is created right after the first window's first painted frame instead of in the window build. A selection made before then is shown once the reader exists, and the reader takes the keymap current at that moment. The view prewarm still waits for the reader to be shown.

### ADR-011 amendment — the reader as built in M5 (2026-10-06)

Every layer of the S2 amendment stays; the hostile suite runs in `tools/ci.sh --ui` (60 cases) with a DNS canary.
- **Live views:** at most `MAX_LIVE_VIEWS` (4). Expanded HTML bodies within one column height of the visible part hold one, nearest first; the others give theirs back and keep their measured height; a focused body keeps its view; a spare view measures the nearest unmeasured body. A view that comes back gets the content filter again unless its message or sender is allowed. Changes above the visible part are held still by moving the column's scroll in the frame clock's layout phase.
- **`cid:`** answers come from the main loop, asynchronously, and only for the load that asked (epochs per view); parts the store doesn't hold come from `FetchPart`.
- **Links:** the isolated world reports the hovered or focused link; the reader shows its target and, when the link's text names another registrable domain (`domain::links`, the PSL) or its address hides a name before `@`, warns and asks before opening. Plain-text bodies link only http(s), `www.` and mailto.
- **Paper** keeps `color-scheme: light` and paints no root background, so a message's body background reaches the canvas; WebKit's `prefers-color-scheme` follows the app's scheme, so a message with dark-mode rules shows its own dark design in a dark theme. Themed links take the accent; colours set only for links don't make a body paper.
- **Remote content per sender:** images load for a message the user allowed this session, or for a sender on the store's list (ADR-005, v8). The CSP and the cookieless session are unchanged; a forged From address borrowing a listed sender's permission is the accepted risk.
- **Print** renders the selected message in a pooled hardened view held by a window that is never shown (WebKit loads only under a window), with Sealwax's header added from the isolated world. **Show Original** shows the source as text and never renders it.

### ADR-011 amendment — the memory measured live (M5 phase B, 2026-10-06)

`reader_memory --live --judge`, five runs on the live session (release; NVIDIA RTX 3070 Ti; the window tiled to 1709×1400): with a typical 10-message conversation open, process-tree PSS **383.5–397.8 MB**, of which NVIDIA's libraries and device mappings are 96.9–97.1 MiB (71.5 in the app, 16.6 in WebKit's web process, 9.0 in its network process); **without them 281.9–296.0 MB**. At most 3 views were live (cap 4). GPU memory by `nvidia-smi`: 47 MiB steady, 55 MiB at peak, all the app's (reader views render without acceleration). Growth after 200 opens: 15.7–26.6 MB (3 of 5 runs over the 20 MB target; the app's share about 10 MiB each run). Whether the driver's mappings count toward the 300 MB bar or the GPU budget (the M1 question, deferred to M5), and the cap and the GPU budget, are the user's decisions at the M5 gate.

### ADR-011 amendment — memory decided at the M5 gate (2026-10-06)

**Status:** Accepted — user decision at the M5 gate, 2026-10-06 ("GPU budget (Recommended)").

**Decision:** the memory bars judge PSS without NVIDIA's driver libraries and device mappings: the reader's process tree ≤ 300 MB with a typical 10-message conversation open, the UI process ≤ 150 MB. The mappings count toward the GPU budget instead, which covers them ("~100 MiB") plus GPU memory ("~64 MiB"). The live-view cap stays at 4. Judged so, the reader measured 281.9–296.0 MB live and M1's UI measurement 114.3 MiB; both pass, the reader with little headroom. Growth after 200 opens (15.7–26.6 MB live, 3 of 5 runs over 20 MB) is a P1 follow-up: measured over 1,000 opens, and fixed before 1.0 if it doesn't level off ("Follow-up (Recommended)").

**Supersedes:** the M1 measurement's open question (whether the driver's share counts toward the UI bar or the GPU budget) and the amendment above's "the user's decisions at the M5 gate".

### ADR-011 amendment — the growth levels off (2026-10-07)

`reader_memory --opens=N` measured the follow-up the M5 gate set: live, the app's process is flat after 200 opens and WebKit's web process after about 1,000–1,200; from 1,000 to 3,000 opens the process tree stays within 394–422 MiB with no trend (two runs, 399.0 and 399.2 MiB at 3,000); headless the tree stops growing at 200 ([TESTING.md](TESTING.md#reader-memory-over-1000-and-3000-opens--2026-10-07)). By the gate's rule ("fixed before 1.0 if it doesn't level off") no fix is needed; the follow-up is closed. The growth over the first 200 opens stays as measured at M5.

### ADR-011 amendment — the corpus's GPU growth was the harness (2026-10-07)

The 118 → 1,350 MiB of GPU memory during M5's `reader_corpus` run came from the harness's own blank-frame checks, which render each whole view (up to 13,000 px) as textures: with them the run reached 1,352 MiB again; with `--no-snapshots`, three live runs held 47 MiB from start to end ([TESTING.md](TESTING.md#the-corpus-harnesss-gpu-memory--2026-10-07)). The reader stays within the GPU budget's ~64 MiB of GPU memory on the whole corpus.

### ADR-011 amendment — WebKit's sandbox can't be turned off from the environment (M9, 2026-10-07)

Built on the user's "Keep WebKit's sandbox on". WebKitGTK 2.52.6 runs its web processes outside bubblewrap when `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS` is set (tried: the web process became Sealwax's own child, in Sealwax's namespaces). `main` removes it before any thread starts, in every build, and logs a warning without its value. The self-tests run with it set, and `assert-web-sandbox` checks that the reader's and the composer's web processes run under bubblewrap in a PID namespace of their own. A container without unprivileged user namespaces can't run WebKit's web processes (ML-095 takes that into account).

### ADR-011 amendment — a narrow design sits on the theme (2026-10-09)

Built on the user's "Is it possible to have the background color (theme dependent) to fill the white space in the emails dependent on the email, so it wraps the original email size? Right now it is hard on the eyes with all that white space" (2026-10-09, a newsletter's column on a light grey wrapper across a dark reader). A paper body gets one more isolated-world helper, `MARGINS_JS`. It finds the design's column: the boxes narrower than their container that show text or media, plus centred text beside them, which must fit within it; text that isn't centred, an image or a background image across a box as wide as its container means the design fills the view, and nothing changes (as when it looks at more than 3,000 elements, or the column would leave less than 48 px). For a column, it sets the root's background to the paper stylesheet's `--sealwax-margins-color` (the theme's background, a user `!important` custom property, so a theme change recolours it in place) with the canvas's colour as a band under the column, and clips the body to the column (`clip-path`), taking the wrappers' backgrounds and borders with it. Only those inline styles change, restored before every new look; it looks again whenever the root's size changes, and the layout never moves, so the measured heights stay exact. It reports `margins`, and the reader drops the paper card's border and surface (`sw-paper-fitted`). Like the other helpers it loads nothing (the unit test covers it); print and export don't run it. Rejected: narrowing the view to the column (the message would see a narrower viewport, and its media queries would switch to its mobile layout); recolouring each wrapper's background instead of clipping (wrappers' borders still ran across the margins).

### ADR-011 amendment — a message that left the list leaves the reader within 150 ms (2026-10-12)

From a user's report on X (Fastmail, a laptop running Omarchy): after a delete in the list, "a second or two" passed before the message left the reader; on the owner's machine it is instant. The M1 rule above ("a message is shown once laid out") kept the shown conversation on screen while the next one was read, prepared and laid out unseen, for up to 3 s. WebKit renders the views without acceleration, so that wait grows with a slower machine and a heavier message, and all along the reader showed a message the list no longer had. Now, when the list selects a message because the one the reader shows is no longer in it (archived, deleted, moved, junked, gone in a sync), the reader keeps the left conversation at most 150 ms (`LEFT_SHOWN`, the PRD's open bar for cached HTML). Then the next one shows as far as it is laid out: its bodies fill in, and the column holds its place as they are measured, as after the 3 s limit. If the next one hasn't been read from the store yet, the left one is hidden until it has (made transparent, kept in the widget tree so a focus in it moves on as usual). On a fast machine the next conversation is laid out within the 150 ms and nothing changes. Moving with `j` and `k`, a click or Previous and Next still waits for the layout, 3 s at most. Rejected: clearing the reader at once (a blank flash on every delete on a fast machine); never waiting for the layout (bodies popping in on every move). Measured in [TESTING.md](TESTING.md#a-message-that-left-the-list-leaves-the-reader--2026-10-12).

### ADR-011 amendment — a pings filter in every view, as WebKitGTK 2.54 dropped `LinkDNSPrefetch` (2026-10-19)

WebKitGTK 2.54 removed the `LinkDNSPrefetchEnabled` preference ([310198@main](https://commits.webkit.org/310198@main), WebKit bug 311010): `Settings::all_features()` no longer lists `LinkDNSPrefetch`, and `<link rel=dns-prefetch>` with an http(s) URL always runs. The only check left before the lookup is the content filter, which WebKit asks about the URL as a `ping` load (as it does for `<link rel=preconnect>` and `<a ping>`). The reader's content filter blocks it, but a message whose images the user allowed loads without that filter, so on 2.54 such a message could make WebKit look up any name it lists. Every reader view now also carries a second compiled filter that blocks `resource-type: ping` loads, whatever the user allowed; it compiles with the content filter, and no view is made, and no HTML shown in one, until both have. The runtime features stay off where WebKit has them, so 2.52 keeps both layers; the unit test expects `LinkDNSPrefetch` up to 2.52 and not from 2.54 (`RETIRED_FEATURES`), so a WebKit that brings it back fails it. Checked on WebKitGTK 2.54.1 under `tools/headless.sh` with the DNS canary: a bare view looked up the names of `<link rel=dns-prefetch>` (all but WebKit's first, dropped while it reads the proxy settings), the same view with the pings filter none; the hostile suite's Show images pass now fails on any name but the images', and fails with the pings filter taken out ([TESTING.md](TESTING.md#dns-prefetch-on-webkitgtk-254--2026-10-19)). Not run on 2.52, which this machine no longer has; WebKit's code for the check is the same there. Rejected: removing `<link>` elements from the HTML before it loads (Sealwax doesn't rewrite message HTML, and the filter also stops preconnects and `<a ping>`, which WebKit checks the same way).

### ADR-011 amendment — moving on and large messages don't wait (2026-10-19)

The owner's decisions on the sign-off sheet (2026-10-19). (1) The 150 ms rule of 2026-10-12 also applies when the selection moves on (`j`/`k`, a click, Previous/Next), not only when the shown message leaves the list: the shown conversation stays at most `LEFT_SHOWN`, then the next shows as far as it is laid out (`Reader::show_next`). A page shown before its first screen is laid out keeps its selected message in place while the bodies above it get their heights, instead of the topmost entry it shows. (2) A body whose inline images must come from the server (a large message stored as its text parts, the images neither stored nor kept in the part cache) counts as laid out once it is measured, without waiting for its `load`: the text shows at once and the images fill in. Tests: `reader-leave` (both cases, with a new `hold-reader-layout` command; without (1) the `j` step stays 3,022.8 ms), `files` (`wait-within 1500` for the large message), `reader-conversation`. (3) A reader in a window starts its web process at startup, after the first frame, instead of when it is first mapped with the first selection: headless, release, the first open after a start went from 107–119 ms (10 runs) to 27–31 ms (8 runs), the first frame unchanged at 300–309 ms (the owner reported about 2 s live, not reproduced headless; the live cause isn't confirmed). The background service, with no window, starts none. (4) The `enable-hyperlink-auditing` setter, which does nothing since WebKitGTK 2.52 and warned at every view, is no longer called in the reader or the composer; `<a ping>` stays blocked by the pings filter.

### ADR-011 amendment — dark styled mail (2026-11-01)

**Status:** Accepted — the owner's word, 2026-11-01 ("do a Dark styled mail setting for #27"), after [issue #27](https://github.com/PixDevsApps/sealwax/issues/27): under a dark theme a styled message shows as a bright white page. It is a 1.x feature taken in at the owner's word (ADR-013), off by default.

**Decision:** `[appearance] dark_styled_mail = true` in `config.toml` (default `false`, applied live like the other appearance settings) turns styled HTML dark when the theme is dark (`Theme::dark_paper`). Themed HTML and plain text already follow the theme and don't change; a light theme keeps the paper card. The paper stylesheet then also carries the theme's background and text (`--sealwax-dark-background`, `--sealwax-dark-text`), the view's background is the theme's, and so is the paper card's surface. A third isolated-world helper, `DARK_JS`, runs before `MARGINS_JS` on every paper body. It reads every element's computed colours first, then sets inline `!important` colours, saved so they can be put back. In OKLab, a background at least half as light as white goes dark (white to the theme's background, lightness kept in order, hue kept, near-greys tinted like the theme); dark text goes light (black to the theme's text); borders follow; text keeps a lightness gap of 0.4 to the background behind it. Darker backgrounds and light text, images and SVG keep their design; a background image stays and the colour under it is mapped. A message with `prefers-color-scheme: dark` rules keeps its own dark design, as before; one with more than 20,000 elements stays as designed. A body left as designed that paints no background gets a white page. Colours change, the layout doesn't, so the measured heights stay exact. A theme change or the setting re-runs it in place (`window.sealwaxDark`, around the margins script, which takes the dark colour for its band). Print and export don't run it.

**Reason:** "theme-aware" for someone else's design can't mean the theme's exact colours without breaking it; mapping lightness and keeping hues is what mail clients' dark modes do, and an opt-in keeps 1.0's paper card for those who prefer a design as sent. Checked on the real corpus (TESTING.md, 2026-11-01): 101 of the 125 styled bodies turned dark, the other 24 have dark-mode rules of their own; every height exact; no text's contrast below 4.5:1 unless the design's own already was; the canary saw nothing.

**Alternatives:** CSS `filter: invert(1) hue-rotate(180deg)` (one line, but it turns images and brand colours inside out and can't match the theme's background); WebKit's own dark rendering of `color-scheme: dark` (it only changes the canvas and form controls, not a design's colours); dark by default (it changes how every styled message looks for everyone; the owner chose a setting); a per-message "original colours" toggle (a follow-up if users ask).

**Consequences:** a dark logo on a transparent background can get lost on a dark page, as in any dark mode; a light photo with dark text on it, shown after Show images, gets light text. The helper loads nothing (`helper_scripts_load_nothing`). Self-test `reader-dark`; the corpus check `reader_corpus --dark-styled-mail`.

## ADR-012 — Repository docs canonical, Notion as a mirror (2026-10-04)

**Status:** Accepted — user decision, 2026-10-04.

**Decision:** The Markdown in this repository (`docs/` plus README and AGENTS) is the project memory, as in Stet (its ADR-012). Notion holds a mirror for overview: the private hub "Mail (working name) — Product Development" and its "Mail Development Kanban" (cards ML-001 to ML-096, same fields and views as the Hertz board). When a task changes state in the plan, its card is updated in the same session. If Notion can't be reached, the plan gets a "Notion sync pending" note. The plan wins any conflict; work never waits on Notion.

**Reason:** the user wanted a kanban for overview. Stet showed that a second canonical source drifts and that work must not stop when the connector is unavailable; a mirror keeps both benefits.

**Consequence:** the operating guide carries the sync rule. The hub and board are renamed when ADR-010 is accepted.

### ADR-012 amendment — the working docs stay local (2026-10-09)

**Status:** Accepted — user decision, 2026-10-09: "I do not want the plan in my repository …, these should be kept local, as they are just for me"; asked which files and whether the history too, they chose the plan with the other working docs, removed from the history as well.

**Decision:** The plan, the product requirements, the operating guide, the research notes, the agents' guide, the milestone reports (`docs/m1/`–`docs/m9/`) and the spike reports (`docs/spikes/`) stay on the owner's disk as the project memory, ignored by git and never pushed; every commit of the history was rewritten without them and force-pushed with the tags. The repository keeps the docs for users and contributors: README, INSTALL, the user guide, building, testing, design, these decisions, security, integrations, OAuth setup and the release notes, which no longer link to the local ones in their user-facing parts (TESTING, DESIGN and these decisions still name local reports as references). A test that read a milestone report reads it only when it is there.

**Consequences:** the working docs have no version history; a backup of them and a bundle of the old history are kept in `.local/backup/`. Commit hashes written before the rewrite name the old history; `.local/backup/commit-map-2026-10-09.txt` maps them to the new one.

## ADR-013 — Lean 1.0 scope (2026-10-04)

**Status:** Accepted — plan approval, 2026-10-04.

**Decision:** 1.0 is the scope in the plan's "Scope control" list: IMAP and SMTP with autodetect and OAuth, conversations, safe reading, triage with Undo, the WYSIWYG composer with drafts and outbox, local search, notifications, background mode, the mailto handler, the live theme, the keyboard set and print; POP3 sits in M8 and can move to 1.x by user decision. Everything else is on the 1.x, Later or Never lists.

**Reason:** the user asked for the core functions, the common protocols and automatic setup first. The review on 2026-10-04 moved COMPRESS, pinned certificates, schedule send, snooze, folder management, server search, rules, List-Unsubscribe and Gmail labels to 1.x.

**Consequence:** moving an item into 1.0 needs a user decision, recorded as a dated entry in the plan and an amendment here.

### ADR-013 amendment — Sign in with Google to 1.x (2026-10-04)

**Status:** Accepted — user decision, 2026-10-04 ([ADR-008 amendment](#adr-008-amendment--sign-in-with-google-deferred-to-1x-2026-10-04)). "Sign in with Google" moves from 1.0 to the 1.x list; Microsoft sign-in stays in 1.0.

### ADR-013 amendment — notifications and background mode (2026-10-04)

**Status:** Accepted — user decision at the M0 gate, 2026-10-04.

**Decision:** background mode (PRD D6) moves from P1 to P0; opt-in autostart stays P1. D5 is reworded: a click on a new-mail notification opens the message everywhere; Archive and Mark read appear where the notification server shows buttons, and stay one key away in the reader.

**Reason:** S6 showed that on Omarchy a notification click reaches the app only while it runs — GLib's freedesktop path can't start a stopped app, and omarchy-shell's history entries carry no live actions — and that omarchy-shell 0.3.1 shows no action buttons.

### ADR-013 amendment — background mode on by default; notifications show sender and subject (M7 start, 2026-10-06)

**Status:** Accepted — user decisions at M7's start, 2026-10-06.

**Decision:**
- **Background mode is on by default** ("On by default (Recommended)"): closing the window keeps Sealwax running, so sync, IDLE and notifications go on; Quit (Ctrl+Q) stops it. The first close shows a one-time notice saying so, and `[background]` in `config.toml` can turn it off.
- **A new-mail notification shows the sender and the subject** ("Sender and subject (Recommended)"). `[notifications]` in `config.toml` can switch to a private mode that shows only that new mail came, with a count.

**Reason:** on Omarchy a notification click reaches Sealwax only while it runs (S6), so background mode is what makes D5 work; the sender and subject are what most mail clients show, and the private mode covers shared screens.

### ADR-013 amendment — M7 gate decisions: notifications and background mode as built (2026-10-07)

**Status:** Accepted — the user's delegation at M7's end ("I trust you and go with your recommendations"), 2026-10-07.

**Decision:**
- **Notifications**: unread mail in an Inbox only; quiet while the focused window's list shows that folder or All Inboxes; up to three of their own within 30 s, then one "N new messages" that replaces itself; normal urgency; the sender (else the address) as the title and the subject as the body, capped at 80 and 200 characters, or "New mail" and a count in the count mode; Archive and Mark Read as buttons where the server shows them; withdrawn when the message is read, moved or deleted anywhere, and when the user switches to the count mode or off. The actions behind a notification take a message id, so they are application actions outside the registry. Per-account muting isn't built (a follow-up).
- **Background mode**: the one-time notice shows when the last window (main or a composer opened alone) closes into background mode, once per user.
- **Opt-in autostart** is built as Start Sealwax at Login (ADR-003's M7 amendment).

**Reason:** the agents' proposals as built; the live check passed on omarchy-shell on 2026-10-07 (a click opened the right message, 14.9 ms with the window open, 73.4 ms from background mode).

### ADR-013 amendment — POP3 kept in 1.0; POP3 accounts as M8 starts them (2026-10-07)

**Status:** Accepted — the lead's recommendations, by the user's delegation at M8's start ("Then start M8, still with your recommendations"), 2026-10-07.

**Decision:** POP3 stays in 1.0 (PRD A9, P1), as the user chose at planning. A POP3 account is added through the setup assistant's manual settings (an "Incoming mail: IMAP or POP3" choice) or `accounts.toml`; autodetect stays IMAP. Its mail is downloaded into local folders (Inbox, Sent, Drafts, Junk, Trash, Archive). By default downloaded mail stays on the server and is never deleted there; deleting after N days, or at once, is the user's setting. The first download doesn't notify; later mail does.

**Reason:** the user wanted POP3 kept (2026-10-04); the defaults are the ones that can't lose mail on the server.

### ADR-013 amendment — Google and Gmail out of scope (2026-10-07)

**Status:** Accepted — user decision, 2026-10-07 ([ADR-008 amendment](#adr-008-amendment--google-dropped-2026-10-07)). Sign in with Google moves from 1.x to Never; Gmail labels leave 1.x; 1.0's app-password guidance no longer names Gmail, which is no longer a listed provider.

### ADR-013 amendment — folders and rules into 1.0 (2026-10-09)

**Status:** Accepted — user decision, 2026-10-09: "Now I need the possibility for users to make subfolders for the inboxes, and to make rules for emails to be routed to the different folders (use industry standards for rules, spam/not spam rules as well)", then "In Sealwax (Recommended)" and "Create, rename, delete (Recommended)". Folder create, rename and delete and local rules move from 1.x into 1.0, with Sieve as the rules' language, run by Sealwax ([ADR-020](#adr-020--folders-and-rules-sieve-run-by-sealwax-2026-10-09)); uploading scripts to servers (ManageSieve) stays on Later.

### ADR-013 amendment — two requests from issues into 1.0 (2026-10-11)

**Status:** Accepted — the user's word, 2026-10-11 ("build #5 and #3"), on issues [#5](https://github.com/PixDevsApps/sealwax/issues/5) and [#3](https://github.com/PixDevsApps/sealwax/issues/3). Into 1.0: **the view a new window opens on** is the one selected when the last window closed (#5), and **a setting for the order of messages in a conversation**, oldest first by default or newest first (#3). Not moved: one row per conversation in the list (#4; ADR-016's M5 amendment stands) and HTML signatures from files (#6; plain-text signatures as decided at the M6 gate).

### ADR-013 amendment — the others in the header and Reply All by default into 1.0 (2026-10-12)

**Status:** Accepted — the user's word, 2026-10-12 ("build both and draft the reply"), on issue [#8](https://github.com/PixDevsApps/sealwax/issues/8). Into 1.0: **a message's header names the others it went to** besides the user ("to me, Tomas Berg and 2 others"; it said only "to me"), and **a setting for whom Reply answers**, `[reader] reply = "sender"` (the default, as before) or `"all"`. With `"all"`, Reply (`r`, Ctrl+R), a card's first button and the quick reply answer everyone the message went to, by the compose rules' Reply All (`compose::reply::recipients`: Reply-To or the sender, the To and the Cc, each once, none of the user's), so a message to the user alone is answered as before; Reply All keeps `a`. A new command, **Reply to Sender** (`reply-sender`), answers the sender alone; it has no key (ADR-017: keys are the user's), and the card shows it in Reply All's place, the message menu in place of Reply All, while Reply is titled "Reply All" in the menu and the palette. The quick reply's label names whom it answers ("Reply to Leah and 2 others"), from the card's headers or, when the message isn't expanded, read from the store.

### ADR-013 amendment — pinned certificates for servers on this computer into 1.0 (2026-10-13)

**Status:** Accepted — the user's word, 2026-10-13 ("Build it for 0.4.8, loopback only"), on issue [#9](https://github.com/PixDevsApps/sealwax/issues/9) (Proton Mail Bridge). Pinned certificates move from 1.x into 0.4.8 and 1.0, **for servers on this computer only** (`localhost`, 127.0.0.0/8, `::1`), with Proton set up through its Bridge ([ADR-007 amendment](#adr-007-amendment--a-pinned-certificate-for-a-server-on-this-computer-2026-10-13)). Pinning a server elsewhere stays out.

### ADR-013 amendment — group by sender and List-Unsubscribe into 1.1 (2026-10-29)

**Status:** Accepted — the user's word, 2026-10-29 ("let's do #24 alongside #14"), on issues [#24](https://github.com/PixDevsApps/sealwax/issues/24) and [#14](https://github.com/PixDevsApps/sealwax/issues/14). List-Unsubscribe moves from the 1.x list into 1.1, with an `is:subscription` search filter and an Unsubscribe command; grouping the message list by sender or domain, on no list before, comes with it. The design is [ADR-023](#adr-023--group-by-sender-and-list-unsubscribe-2026-10-29).

### ADR-013 amendment — pinned senders, its own release (2026-10-31)

**Status:** Accepted — the owner's word, 2026-10-31, on issue [#26](https://github.com/PixDevsApps/sealwax/issues/26) ("Own release when it is finished"), after the reporter's two use cases. Pinning senders, on no list before, is built for a release of its own, 1.1.2 (the owner, 2026-10-31), which the owner reviewed before it was committed. The design is [ADR-024](#adr-024--pinned-senders-2026-10-31).

### ADR-013 amendment — four 1.x items into 1.2 (2026-11-03)

**Status:** Accepted — the owner's word, 2026-11-03, choosing what goes into 1.2: "Unread count + bar widget (#17); Forward as attachment; Go to Folder… picker (#12); Saved searches". From the 1.x list: an Omarchy bar unread widget ([#17](https://github.com/PixDevsApps/sealwax/issues/17)) with an unread count other programs can read, forward as attachment, and saved searches; and a Go to Folder… picker, on no list before, from [#12](https://github.com/PixDevsApps/sealwax/issues/12). The rest of the 1.x list (COMPRESS, pinned certificates for servers elsewhere, schedule send, snooze, server-side search, templates) stays there. How each is built, its keys (ADR-017) and the interface the widget reads are decided before each is built.

### ADR-013 amendment — 1.2's four items and HTML signatures are 1.5.0 (2026-11-16)

**Status:** Accepted — the owner, 2026-11-16: "Do phase 3, the 1.2 theme and #6., and close #17 and #6. For the 1.2 theme: You choose the best options", after the proposal of the same day (1.5.0: architecture phase 3, the four items of the amendment above and HTML signatures; then PGP; then a conversation view).

**Decision:** the four items of the 2026-11-03 amendment ship in 1.5.0, the version number 1.2 having gone to other releases, with HTML signatures from files ([#6](https://github.com/PixDevsApps/sealwax/issues/6)) from the 1.x list. Their choices are in [ADR-029](#adr-029--150-the-unread-count-as-a-file-saved-searches-with-the-layout-html-signatures-from-files-2026-11-16).

### ADR-013 amendment — the conversation view (#4) is 1.5.2 (2026-11-17)

**Status:** Accepted — the owner, 2026-11-17: "Let's work on GitHub Issue #4", then "I want this out as soon as it is done (first I need to test it for my self)", as 1.5.2 ("Sorry, meant 1.5.2"). The 2026-11-16 plan had PGP (#32) as 1.6.0 and the conversation view as 1.7.0; the conversation view goes first, in 1.5.2, and PGP after it. How it is built: [ADR-016 amendment](#adr-016-amendment--group-by-conversation-one-list-row-per-conversation-2026-11-17).

### ADR-013 amendment — a language choice: translations off the Never list (2026-12-04)

**Status:** Accepted — the owner, 2026-12-04: "I want to add a select language option, I go with all your recommendations for that. And we do this first today", after [issue #52](https://github.com/PixDevsApps/sealwax/issues/52) asked for Simplified Chinese and offered the catalog. "Translations in 1.0" stood on the Never list; 1.0 is past, and translated catalogs with a language choice move to the 1.x list and are built first, then a local encrypted backup (issue #54). How: [ADR-033](#adr-033--a-language-choice-fluent-catalogs-built-into-the-binary-2026-12-04).

### ADR-013 amendment — Load Older Mail… and a longer first sync onto the 1.x list (2026-12-06)

**Status:** Accepted — the owner, 2026-12-06: "Let's accept, I go with your recommendations. Post a reply, and start the implementation", on [issue #59](https://github.com/PixDevsApps/sealwax/issues/59), which asks to load a folder's older mail back to a chosen day, with progress and a way to stop it, and how far back an account's first sync goes. Both join the 1.x list and are built now, beside the language choice; the local encrypted backup (issue #54) stays next. Downloading the bodies of that older mail for offline reading stays off the list: a later decision. How: [ADR-035](#adr-035--load-older-mail-back-to-a-day-or-the-whole-folder-first_sync-per-account-2026-12-06).

### ADR-013 amendment — a local encrypted backup onto the 1.x list (2026-12-15)

**Status:** Accepted — the owner, 2026-12-15 ("go with your recommendations"). The [2026-12-04 amendment](#adr-013-amendment--a-language-choice-translations-off-the-never-list-2026-12-04) put a local encrypted backup ([issue #54](https://github.com/PixDevsApps/sealwax/issues/54)) next after the language choice; this one says what that covers. On the list: **Export Backup…**, one file encrypted with a passphrase, and **Restore from a Backup…** in a new installation's setup assistant. Off the list: copies to WebDAV, S3 or any other server, syncing between computers, an unencrypted export, scheduled backups, and restoring into a Sealwax that already has accounts. How: [ADR-036](#adr-036--a-local-encrypted-backup-one-age-file-restored-only-into-an-empty-profile-2026-12-15).

## ADR-014 — WYSIWYG composer in an editable WebKit view (2026-10-04)

**Status:** The WYSIWYG format is accepted — user decision, 2026-10-04 (over a Markdown composer). The mechanism is proposed; S7 confirms it.

**Decision:** an editable WebKit view (separate from the reader views) using WebKit's native editing commands, with toolbar state from `EditorState`. A small isolated-world script serialises the HTML, cleans pasted content and turns inline images into `cid:` parts. Each message goes out as multipart/alternative with an html2text plain-text part ([ADR-007](#adr-007--smtp-mime-and-privacy-defaults-2026-10-04)). Spell check uses WebKit's enchant support when hunspell dictionaries are installed (optdepends).

**Alternatives:** a Markdown composer in GtkSourceView (faster to build; the user preferred WYSIWYG); a GtkTextView with tags and a hand-written HTML serialiser (poor fidelity for quoted HTML).

**Consequence:** M6 grows by about 6–10 days; fcitx5 and Norwegian dead-key typing are part of S7's pass bar.

### ADR-014 amendment — S7 results (2026-10-04)

S7 confirms the mechanism with conditions. Formatting, toolbar state, undo and paste cleaning pass; the measured edit-to-painted-frame latency (live, 144 Hz, release) passes only without hardware acceleration:

| Composer view | p50 | p95 |
| --- | --- | --- |
| WebKit default (accelerated) | ≈ 14 ms | 16.0–24.1 ms — fails 16 ms |
| `hardware-acceleration-policy = NEVER` | 8.0–10.0 ms | 9.9–11.9 ms (max 15.8 ms) |

Decisions:

- The composer view sets `hardware-acceleration-policy = NEVER`. The setting is per view; the reader keeps the default unless S2 says otherwise.
- WebKitGTK binds only Ctrl+B, Ctrl+I and Ctrl+A in editable content, so the app binds Ctrl+U, Ctrl+Z, Ctrl+Shift+Z / Ctrl+Y, Ctrl+K and a paste-without-formatting key as actions (under ADR-017's audit).
- Spell check is enabled only when WebKit reports at least one language. Optional dependencies: `hunspell` with `hunspell-en_us` and others; Norwegian comes as `aspell-nb` / `aspell-nn` through enchant.
- Quirks the composer must handle: unlink needs a selection; quote and indent are both `<blockquote>` (indent is told apart by WebKit's margin style); strikethrough writes `<strike>`; lists arrive wrapped in a `div` with a trailing `<br>`; when both are offered, the paste event shows only `text/html`; an image-only clipboard is converted by the helper from a `blob:` image to a `cid:` part.

Still open: the user's fcitx5 and Norwegian dead-key check (`bash spikes/s7-composer/manual-check.sh`); a re-measure on a 60 Hz display and scrolling of long quotes without acceleration, before M6.

### ADR-014 amendment — the user's fcitx5 check (2026-10-06)

The user ran S7's manual check on the live session with fcitx5 and approved it ("approved", 2026-10-06). With acceleration off, key press → painted frame was p95 10.51 ms for every text key (n=85) and 11.24 ms for æ/ø/å, under the 16 ms bar; dead keys arrived as fcitx5 commits after preedits. One of the five instruction lines was typed exactly; € (Compose), ô and ü weren't exercised. Still open: the 60 Hz re-measure and long-quote scrolling, before M6.

### ADR-014 amendment — the composer in its own window (M6 start, 2026-10-06)

**Status:** user decision at M6's start ("Its own window (Recommended)", 2026-10-06). The full composer is a window of its own for each draft, as the approved mock draws it ("New message" with its From chip): Hyprland tiles it beside the main window, several drafts can be open at once, and a `mailto:` link from a browser opens one without taking over the reader. The quick reply stays in the reader, under the conversation, and expands into a composer window. The composer window installs its own `win.` actions for the Composer scope (Send, the formatting commands, Attach File…, Discard Draft); the alternative, the composer in the reader's pane, was declined.

Still open from S7: the 60 Hz re-measure (the user's; it changes the monitor's settings). Typing in the real composer and long-quote scrolling without acceleration are measured live in M6 (authorized 2026-10-06).

### ADR-014 amendment — the composer as built (M6, 2026-10-06)

Built in M6.
- **The window:** one application window per draft, shown at once and filled when the draft is ready; S7's hardened editable view in a web context and process of its own, with every layer S7 proved and `hardware-acceleration-policy` NEVER; the toolbar follows the editor's state; every Composer command is a `win.` action of the composer window, its keys installed on the window and before WebKit on the body, so Ctrl+B and Ctrl+I toggle once and Ctrl+Z never reaches the main window's mail Undo. Pasted and dropped images become `cid:` parts in the blob store, served only to the view that holds them.
- **Drafts** save to the store 1.5 s after the typing stops and at most 4 s after the first unsaved change; drafts left open reopen after the first frame. A `kill -9` while typing lost at most 3.51 s in 12 runs (the agent's) and 3.34 s in 6 (the lead's, load average about 19); every reopened draft held exactly the start of what was typed.
- **Quoted HTML cleaned in Rust:** HTML that enters a draft without the paste cleaner (a quoted or forwarded original, which the quick reply sends without a WebView, and a draft read back from the Drafts folder) goes through `domain::compose::clean`: an html5ever 0.39 pre-pass with S7's presentational rules, then **ammonia** (pinned `~4.1.5`, sharing html5ever with html2text) as the allowlist with S7's rules (links only http(s) and mailto; images only `https:`, `cid:` and typed base64 `data:`). Remote images in a quote are kept as the original had them and never loaded in the composer (a proposal for the gate).
- **Live, on the user's session** (authorized at M6's start; `app/examples/composer_live.rs`, 144 Hz, the window tiled 1709×1400): an edit to the painted frame in the real composer's editor, p50 8.15 ms and p95 9.94 ms in a small document (n=80) and p50 10.15 ms, p95 12.35 ms above a 199 KB quoted thread (n=40); scrolling that thread at 1,500 px/s, frame interval p95 14.62 ms over 282 frames. S7's open items "typing in the real composer" and "long-quote scrolling without acceleration" are closed; the 60 Hz re-measure stays the user's.
- **Spell check** stays off without a dictionary (this machine has none).

### ADR-014 amendment — the composer docked in the main window (2026-10-08)

**Status:** user decision, 2026-10-08 (a UI tweak, with a screenshot of Gmail's composer: "I want the email composer to open inline (like the Gmail composer in the screenshot), not in a new tile as it does now"). It reverses the M6-start amendment above: the composer is no longer a window of its own.

**Decision:** each draft is a **card docked over the panes** at the main window's bottom right (`window::dock`), with the same content as the window had. Its header adds **Minimize** (the card shrinks to its header, 300 px wide, named by the subject; a click on the header opens it), **Expand** (up to 1,000 × 820 px in the middle of the panes over a dimmed backdrop, the other cards hidden; Shrink or a click on the backdrop puts it back) and **Close** ("Save and close": the draft is kept, or discarded when nothing was typed into a new one). An open card is 640 × 600 px, 16 px from the right edge; newer cards open to the left of older ones and the oldest open ones minimize when they no longer fit; while one pane fills the window an open card fills the panes above the minimized ones.

- **Actions:** each card inserts its own `win` action group holding only the Composer commands (`actions::install_composer_actions`); inside the card it hides the main window's actions of the same names. The Composer scope's keys are attached to the card (bubble) and before WebKit on the body (capture), as they were to the window. The application accelerators (Compose's Ctrl+N, the command palette, Search, Refresh…) are the main window's and work from a card; the palette opened in a card lists and runs the card's commands too (`palette::present_titled` takes the card's group).
- **Focus:** a card the user opens takes the focus (To while it is empty, else the body); drafts reopened after a crash open without taking it (the main window's list keeps it). Minimizing, closing or sending gives the focus back to where it was before the card took it, else to the message list. In the Tab order the cards come after the panes. Escape in a card stops there, so it never leaves the list's select mode behind it.
- **No main window:** a `mailto:` link, `--compose` or a notification's Open with no main window shown shows one and docks the card in it (a composer window alone before, ML-078). `--compose` to a running Sealwax brings its window forward.
- **Closing the main window** (into background mode) first saves every card's draft and closes the cards, the drafts kept; Quit saves them too. Both wait for files and images still being added and for the quick replies, and nothing goes before all is kept (2026-12-17, `composer::ready_to_leave`): a draft that can't be saved is asked about (Keep Editing, Try Again, or go anyway), a file that can't be added keeps its card, and after three seconds a dialog offers to stay or go. A Quit nobody can answer (a signal) saves for at most three seconds (`composer::save_all`). A card closed by itself waits the same way and comes back when it fails.
- **A forward that can't have all its files** asks before a draft is made (the user, 2026-12-17): the dialog names them, inline images too; Cancel, the default, makes nothing, and Forward Without Files goes on. It used to be a line in the composer's footer, gone when the draft was opened again. An empty file of a message that is whole isn't missing, and a file that can't be stored on this computer is its own error.

**Consequences:** a composer can no longer be tiled beside the main window or moved to another workspace; Hyprland's close no longer applies to it. The self-test commands take the card (`assert-composer state|bounds|backdrop`, `composer-pointer`); `reply-mailto-alone` became `reply-mailto-start`; new `composer-dock`.

### ADR-014 amendment — sending from any account (2026-10-12)

**Status:** Accepted — the user's word, 2026-10-12 ("build #7"), on [issue #7](https://github.com/PixDevsApps/sealwax/issues/7): a new message from All Inboxes could only be sent from the first account.

**Decision:** The composer's senders (`composer::backend::Sender`, now with its `account`) are every account that sends, in the sidebar's order, each its own address then its identities; an account no settings file lists (no server) is offered only for its own drafts. The draft starts from the same account as before (the list's account; in All Inboxes the selected message's, else the first). Picking another account's sender sets the draft's account: the store's save already moves a draft between accounts (the old account's copies to delete, the upload state reset), the Message-ID moves to the new domain as for any sender on another domain, and the old account hears `DraftsChanged` so its copy goes at once. Replies may switch too. Not built: a configurable default account for new messages (the issue's optional point).

### ADR-014 amendment — a default account for new mail from All Inboxes (2026-11-23)

**Status:** Accepted — the user's word, 2026-11-23 ("Both", to building it and a reply), on [issue #43](https://github.com/PixDevsApps/sealwax/issues/43): the optional default that ADR-014's amendment of 2026-10-12 left unbuilt.

**Decision:** `config.toml`'s `[compose] default_account = "<key>"` names an account by its `accounts.toml` key (the stable name, ADR-026; the store's `AccountId` doesn't survive a deleted cache). A new message opened while the list shows All Inboxes starts from that account, selected message or none (`compose_actions::new_message_account`); the composer takes the account's signature and senders as for any account, and From stays changeable. Everything else is unchanged: one account's folder uses its own account, replies and forwards the message's, and a key no account has is ignored. `compose_account` is left as it was, because the move and go-to destinations (`go_to::destination`) follow the selected message, not this default. Mailto links still start from the first account.

**Why a file setting, not a flag in `[[account]]`:** `AccountSettings` is built in about forty places, and "at most one default" is a rule the file would have to police; one key in `config.toml` can't conflict with itself. A control in the account's edit dialog is possible later (it already writes `label` and `color`).

## ADR-015 — Op queue: optimistic overlay, Undo, at-most-once send (2026-10-04)

**Status:** Proposed.

**Decision:**
- An op row and its local overlay are written in one transaction. Sync always writes what the server says; the UI shows server state plus overlays; sync never clears an overlay whose op is pending.
- Ops are UID-based and idempotent (`+FLAGS` / `-FLAGS`, never a full replace); a MOVE of a UID that no longer exists counts as done. Ops record `(folder, uidvalidity, uid)` and are re-targeted by Message-ID after a UIDVALIDITY change.
- Archive, delete, move and send carry `not_before = now + 5–10 s`; Undo inside the window cancels locally; after it, Undo queues the inverse op. Only the last action is undoable from the toast.
- Per-message FIFO, batched into UID sets per folder; flag ops merge, move chains collapse.
- After a crash, in-flight ops replay idempotently — **except Send, which is at most once**: a message left in "sending" asks the user.

**Consequence:** a crash-during-queue replay test and undo-window tests gate M4.

### ADR-015 amendment — S1 results (2026-10-04)

From the fault-injection runs:

- Ops that create messages (APPEND, COPY) record the target's UIDNEXT before the first attempt; a retry first looks for the message among UIDs at or above it.
- Replaying a MOVE of a UID that no longer exists is harmless. A COPY-based move (servers without MOVE) is **not** idempotent — a blind replay made two copies — so it goes through the same UIDNEXT check.
- Without UIDPLUS, EXPUNGE removes every `\Deleted` message in the mailbox, not just the op's. The queue expunges only with `UID EXPUNGE` (UIDPLUS); otherwise it leaves the message flagged `\Deleted` and hidden locally.
- STORE runs in a read-write SELECT: Dovecot answers "OK Store ignored" in an EXAMINEd mailbox.

### ADR-015 amendment — the op queue's store side and writes as built (M4 phase A, 2026-10-06)

Built in M4's phase A; the runner on the actor is phase B.
- **Ops:** one per message per action, FIFO per message, each recording the folder, UIDVALIDITY, UID and Message-ID, the flags and folder the user saw (for Undo), `not_before`, attempts and, for moves, the target's UIDVALIDITY and UIDNEXT before the first attempt (the "mark"). Written with the overlay and the counts in one transaction and one change event, at the writer's interactive priority: one message's change event p99 ≤ 3.85 ms at 100,000 messages.
- **Planning** is `domain::triage` (M4's contract): the store groups an action's messages by folder and plans each group with the account's folders.
- **Due:** a message's not-started ops whose `not_before` has passed fold into one action (flags merge, flags before a move travel with it, move chains collapse, A→B→A is done without the server); a started run is retried as it was. Groups per folder and action carry UID sets.
- **Outcomes:** done turns the overlay into the server's state in the same transaction (a move with a confirmed new UID re-homes the row, body and full text kept; without one the target's sync fetches it); transient failures keep the overlay; permanent ones drop the ops, show the server's state and are reported (`Event::OpsRefused`). A MOVE of a UID that no longer exists counts as done, as does a pending move or expunge of a row sync saw go.
- **Retries are idempotent:** an attempt that may have done part of the change first reads the Message-IDs of the target's UIDs from the mark up, keeps what is already there and removes only its source copy, then moves or copies the rest. Measured: 250 runs with the reply of MOVE, COPY, the `\Deleted` STORE or UID EXPUNGE lost or the connection cut on send, 2,325 messages moved, 0 duplicates, 0 lost; a blind replay duplicated 5 of 5 on both Dovecots.
- **Undo:** ops not started are dropped (nothing reaches the server); otherwise inverse ops from the state at queue time, without a window. Deleted for good, or moved where no UID was reported and no copy is found, is reported lost.
- **UIDVALIDITY:** a reset folder's ops wait for its next sync and find their messages by Message-ID; those still waiting when its first sync finishes are refused.
- **A folder marked read:** the messages the store holds as per-message ops, and the server's unread below a windowed folder's floor as one op; the writes search `UNSEEN UNDELETED` first so the UIDs they mark are known.
- **Local accounts** have no server: their ops and Undo apply at once.
- **The runner** (phase B) holds the source's and the target's pass locks, in folder order, while it runs a group and records it.

### ADR-015 amendment — the op runner as built (M4 phase B, 2026-10-06)

Built in M4 on the actor, the store's op queue and the write module.
- **The runner** lives on the account's command connection and runs before its passes: after every login, on `OpsQueued`, and when the next undo window or retry ends (`DueOps.next`). Never on the IDLE connection.
- **A group** (one folder, one action, a UID set) holds its folders' pass locks (the source's, a move's target's, in folder order) from before its first command until its outcome is recorded. A move takes the target's mark before its first attempt; every attempt is counted in the store before it starts, so a cut, `Reconnect`, a stop or a crash leaves it to run again as a retry.
- **Failures:** retried with the actor's backoff up to 5 attempts, then refused (a proposal); refusals for good put the messages back and reach the app as `OpsRefused`, those the sync paths made too; a full mailbox keeps the ops and shows quota full until a move or delete gets through; a changed UIDVALIDITY hands the folder to its pass, and the store re-targets by Message-ID.
- **A folder marked read:** the store's op for the unread below the floor runs as the write module's `mark_folder_read` up to the floor. Undoing it after its window would need the UIDs it marked kept in the store (a proposal); until then Undo reports them lost.
- **Measured on the testbed:** the crash replay (MOVE, COPY, STORE, EXPUNGE; the connection cut or the engine stopped hard, then a new engine on the same store; three servers; 110 runs, 506 messages): 0 duplicates, 0 lost, the store equal to the server every time. An Undo inside the window sends nothing (the proxy recorded every client line); one after it brings the same row back with its body. 15 randomized two-client runs with local triage, Undo and a UIDVALIDITY reset each: 0 differences.

### ADR-015 amendment — the app on the op queue (M4 phase B, 2026-10-06)

Built in M4. The app queues every triage action with `Store::queue_triage` (Mark Folder as Read with `mark_folder_read`) and undoes with `Store::undo`, awaiting the replies on the main loop, then sends `Command::OpsQueued` for each account the reply names.
- **The undo window** is 7 s (a proposal within this ADR's 5–10 s): archive, delete, junk, move and Mark Folder as Read carry it; flag changes run at once. Only the last action is undoable from the toast; `z` and Ctrl+Z undo it after the toast too.
- **Undo of deleting for good** asks the store, which brings back what hasn't reached the server; a local account (no server) deletes at once and offers no Undo.
- **The offline banner counts the pending ops** ("3 waiting"), read on the store's reader after each action, Undo or change event and every 3 s while ops wait.
- **Same frame:** the store's change event arrives within the frame on fixture stores (handler → list changed p50 0.33–0.76 ms, one message's p95 ≤ 4.86 ms, headless), so the list applies the store's events and predicts nothing.

### ADR-015 amendment — M4 gate decisions (2026-10-06)

**Status:** accepted for triage by the user at the M4 gate ("Accept all", 2026-10-06); the at-most-once send stays M6's.
- **The defaults as built:** the undo window 7 s; no toast for one message's read or star change; a message marked read when it opens; the next message selected after an action; deleting from the Trash asks nothing and can be undone only while it hasn't reached the server; Mark Folder as Read waits for the window too; done ops kept for Undo from the newest 50 actions; 5 attempts, then a change is refused; moves and deletions retried while the mailbox is full; the offline banner counts the changes waiting.
- **Not built:** Undo of a folder marked read after its window (a P2 proposal).

### ADR-015 amendment — the outbox as built (M6, 2026-10-06)

Built in M6; the at-most-once send this ADR left to M6.
- **States** (the store): queued until `not_before` (the undo window, 7 s like triage's: a proposal), sending (from just before DATA, committed with a full sync, with the built bytes and envelope), uncertain, sent. Each step is a compare-and-set: only an entry still queued as the due list read it (its draft revision and its time) starts, is refused or is put off, so an Undo between the due list and the start wins, also when the message is queued again meanwhile. Before DATA, or on a 4xx, it is queued again with the same bytes; a 5xx or a refusal puts it back as an editable draft with the reason.
- **At most once:** at the engine's start every sending entry becomes uncertain (`Event::SendUncertain`) and is never sent again until the user says send again (the same bytes and Message-ID), it was sent, or back to a draft. A property test over random queues, Undo, outcomes, stops and the user's answers passed 3,000 cases, and a planted fault that lets uncertain sends go again fails it.
- **The runner** (the account's actor, after the op runner): one SMTP connection per round of due sends; the store's start before DATA; a stop or `Reconnect` while the data goes out records the send uncertain first; offline or a login the user must fix keeps it queued. On Stalwart through the fault proxy, cuts and hard stops at five steps (4 seeds, 40 runs): the 20 that couldn't have delivered went exactly once, the 20 uncertain ones were never resent before the answer, "send again" sent once more (10 of 10), "it was sent" nothing (10 of 10), and an Undo inside the window put no MAIL FROM on the wire.
- **After the send**, one transaction records it, queues the source's `\Answered` or `$Forwarded` in the op queue and the draft's Drafts copies for deletion. The Sent copy is skipped for servers that save their own (Microsoft, Gmail); otherwise it is looked for from the mark taken before the send and appended `\Seen` when absent.
- **The app:** "Message queued" with Undo for the window (the send becomes the last action, so `z` and Ctrl+Z undo it too), "Message sent", a 10 s toast when a send fails for good with Open, and the window's banner for a send that may have gone ("Was the message sent?": Send Again, It Was Sent, Back to Drafts, Later); the offline banner's count includes waiting sends.

### ADR-015 amendment — M6 gate decisions (2026-10-06)

**Status:** accepted by the user at the M6 gate ("Accept all (Recommended)", 2026-10-06); this ADR's at-most-once send is built and accepted. The proposals in this ADR's, ADR-007's, ADR-009's and ADR-014's M6 amendments stand as built: the undo-send window 7 s; one refused recipient refuses the whole send; a send uncertain once the message's bytes start going out; the Sent copy skipped for servers that save their own (Microsoft, Gmail), else looked for from the mark and appended; one SMTP connection per round of due sends; sends kept queued while the login needs fixing, retried without a cap; drafts to the Drafts folder 30 s after the last save while open, 10 s once closed; plain-text signatures; remote images in quotes kept and never loaded in the composer; forwards without In-Reply-To or References; no User-Agent or X-Mailer; References trimmed to 20; the HTML parser crates capped in the logs. At the same gate: text on the accent keeps its 3:1 contrast; Enter, `o` and a double click open a Drafts-folder message in the composer; the keys in [ADR-017's M6 amendment](#adr-017-amendment--m6s-keys-accepted-m6-gate-2026-10-06).

### ADR-015 amendment — POP3 accounts' ops and outbox (M8 phase A, 2026-10-07)

Built in M8's phase A. A POP3 account's ops are done at once in the store, with Undo, like a local account's. The outbox's sending is shared by the IMAP and POP3 actors (`outbox::Submission`), at most once as before; a POP3 account's Sent copy is filed into its local Sent folder (`SentCopyDone::Filed`), also when its SMTP server saves one of its own, and its drafts' copies are rows of its local Drafts folder (IMAP's timing: 30 s after the last save, 10 s once closed). Raw messages left by ops done at once are deleted by the POP3 actor after each pass.

### ADR-015 amendment — a build that stops Sealwax isn't run again (M9, 2026-10-07)

Before a send's message or a draft's Drafts-folder copy is built, the store records it (schema v12) until the build returns. At the engine's start, a send left so goes back to its draft, failed (`SendFailure::Interrupted`; never sent, the user sends it again), and a copy left so waits for the draft to change: a message whose build ends the process is built at most once per user action, not at every start. At-most-once sending is unchanged. Verified by store tests, the at-most-once property test (3,000 cases, with a planted fault failing it) and an engine start; no real abort mid-build was tested. The toast's text ("Your message wasn't sent: Sealwax stopped while preparing it. It's back in your drafts.") is a proposal for the user.

### ADR-015 amendment — rules' ops and the copy (2026-10-09)

Built for rules ([ADR-020](#adr-020--folders-and-rules-sieve-run-by-sealwax-2026-10-09), part B1): `Store::queue_rules` queues what an account's rules decided for messages that arrived as one batch (kind 4) due at once, with its overlay: a move and flags as triage queues them, and a new op kind, the **copy** (4), for `fileinto :copy` and a second `fileinto`. A copy changes nothing the user sees; in a message's chain it runs on its own, after the changes before it and before those after it (the due run is cut at it). The runner sends `UID COPY` after taking the target's mark, as a move does, and a retry looks for the copies by Message-ID above the mark first and copies only what's missing (`imap::write::copy_messages`). A refused copy is reported as its own kind (`Refused::Copy`); Undo drops a copy that hasn't started and leaves one made (neither restored nor lost); a copy pending when another program moves the message away counts as done with the move. Local accounts' copies are left to the caller, which stores them again from the message's bytes. Verified by store tests, the fake server and the testbed (Dovecot, Dovecot IMAP4rev1, Stalwart: copied once, the retry copied nothing).

### ADR-015 amendment — a move the store can't place syncs its target at once (2026-10-09)

**Status:** Accepted — a fix for the user's report, 2026-10-09: "The subfolders also needs a number in front of it that tells how many unread messages ther is, tested it with rules now, and the new mail went to the right folder, but the folder didn't state any unread messages". On their server (no COPYUID in its MOVE replies, folders under `INBOX.`), a rule's move left the Inbox at once, but the folder it went to, created that day and never synced, showed neither the message nor its unread count until its next pass, up to the account pass (2 minutes) or until the user opened it; the store recorded the moves without new UIDs (`ops.new_uid` empty) and the folder's first sync fetched them 71 s later.

**Decision:** `Store::ops_done` answers `Recorded::unplaced`, the folders moved messages went to where the store can't place them (no new UID, or a target never synced), and the op runner runs those folders' passes at the end of its round, as it does for a UIDVALIDITY change; a copy's target too, since a copy shows only after its target's pass. The moved messages then show in the target, counted, within the round (0.56 s in the engine's test against a fake server without COPYUID), and aren't new mail there (the account's record of its own moves). A target never synced gets its first sync then, within its window, as opening it would. Moves the store places by COPYUID cost no pass.

### ADR-015 amendment — why a send's outcome is unknown (2026-10-11)

**Status:** Accepted — the user's word, 2026-10-11 ("build 2 and 3"), on [issue #2](https://github.com/PixDevsApps/sealwax/issues/2): a Microsoft 365 reply to the message's end longer than lettre takes (a line over 1,000 bytes, lettre 0.11.23's fixed cap) made a send uncertain, and the banner said "Sealwax stopped while it was sending", though it hadn't.

**Decision:** An uncertain send carries why (`api::UncertainReason`): **Stopped** (Sealwax stopped mid-send, found at the next start, or the account's sync was stopped mid-send), **NoReply** (the connection closed, broke or timed out before a reply to the message's end) or **UnreadableReply** (a reply came that can't be read: a line or a whole reply longer than lettre takes, or not SMTP). An unreadable reply stays uncertain, not refused: it may be a 250. The engine tells them apart by lettre's own words for its errors (lettre reports a closed connection as a response error too), never the server's text, and logs the stage and why ("a reply line longer than lettre's 1000 bytes", "no reply in time") without it. The reason travels in `Event::SendUncertain`; the app keeps it for the session and words the banner and "Was the message sent?" by it, and a send left uncertain from an earlier session says only "Sealwax couldn't confirm that a message from … was sent." The store is unchanged (no schema change). At-most-once sending is unchanged: an uncertain send is never sent again without the user.

**Not done:** a longer line limit needs lettre (the cap isn't configurable); an upstream issue waits for the user's word.

**Later the same day** (the user: "build both", the issue's fifth suggestion): the banner and the question name the message: its subject (capped at 60 characters), account and when its send started ("“Quarterly report” from Work (today at 14:32)"), read with the outbox (`OutboxEntry::subject` and `started`, whose `Debug` leaves the subject out; no schema change). Marking drafts kept only on this computer, the suggestion's second half, isn't built.

### ADR-015 amendment — lettre patched for longer reply lines (2026-10-13)

**Status:** Accepted — the user's word, 2026-10-13 ("If it's easy to do a small patched copy of lettre that changes only the limit, let's do it"), after [lettre/lettre#1168](https://github.com/lettre/lettre/issues/1168) (filed 2026-10-11) had no answer.

**Decision:** Sealwax builds with lettre 0.11.23 vendored in `vendor/lettre/` through `[patch.crates-io]` (the workspace and `fuzz/`), the published crate unchanged but for one constant: a reply line may be 16,384 bytes instead of 1,000 (the limit issue #2's reporter tried). The 100,000-byte cap on a whole reply stays, so a reply's memory is bounded as before. A Microsoft 365 reply to the message's end with a line of 1,000–16,384 bytes is now read, so the send is sent, refused or deferred as its code says instead of uncertain; a longer line is still `UnreadableReply`, logged as "a reply line longer than 16384 bytes". `tools/advisories.py` now matches path packages too, so the vendored lettre is still checked against RustSec. [vendor/README.md](../vendor/README.md) says how to check the copy against crates.io and how to drop it.

**Consequence:** lettre is no longer updated by `cargo update`; a lettre release is taken by copying it into `vendor/` with the same change, or by dropping the patch once lettre fixes #1168.

### ADR-015 amendment — lettre's reply reading bounded (2026-10-24)

**Status:** Accepted — the owner's word, 2026-10-24 ("please do what you suggested regarding the SMTP issue"): fix the resource exhaustion found in lettre's reply reading.

**Decision:** The vendored lettre gets two more changes, both in `read_response` (async and sync) and marked "Sealwax's patch". (1) A line is read through `take(MAX_RESPONSE_LINE_BYTES + 1)` and then checked, where lettre read the whole line before checking it, so a reply that never ended a line grew without bound until Sealwax's timeout. (2) The whole reply goes to `parse_response` only once that can give more than "incomplete". lettre's grammar ends each line at a CRLF, so `is_continuation` checks each finished line once and `may_continue` checks the start of an unfinished one. lettre parsed the whole reply again after every line, which took quadratic time that no timeout stopped, because the reply was already read and the parse never yielded. A naive fix that skipped parsing while every read line was a continuation line is undone by one first line ending in a bare LF (605 s in the test). Results are lettre's own for every reply: 2,000,000 random replies and 26 built at the limits read the same before and after. The one exception is a line over the limit that also holds invalid UTF-8, which is now "too long" instead of an encoding error.

**Consequence:** the patch is no longer one constant. Moving to a newer lettre means making all three changes again, and dropping the patch needs lettre to fix all three. The endless-line and many-lines tests in `engine/src/smtp/submit/tests.rs` hold the behaviour. The many-lines test checks the time taken, since a timeout can't catch a parse that never yields.

### ADR-015 amendment — SMTP AUTH turned off after setup holds the sends (2026-10-26)

Built on the user's "Start item 5's small 1.0.x fixes, one commit each, as PLAN.md describes" (2026-10-26), the follow-up to [issue #21](https://github.com/PixDevsApps/sealwax/issues/21): since 1.0.1 setup reads Microsoft 365's refusal ("SmtpClientAuthentication is disabled") as `LoginFailure::SmtpAuthDisabled` and says so, but when an admin turned SMTP AUTH off after the account was added, sending took the same refusal as a passing failure (`SubmitFailure::Retry`): the message waited and was tried again and again, and nothing told the user why.

- **Decision:** a submission login refused as `SmtpAuthDisabled` is an account problem (`SubmitFailure::Account`), as a refused password is: the sends wait and are tried again with the outbox's backoff, and the account's status is `NeedsSignIn(SmtpAuthDisabled)` until a send gets through. The app shows that as its own state, **sending off**, not "needs sign-in", since signing in again can't help: the warning dot (reading still syncs) and a banner in the warning tint, "Sending is turned off for <account>", which says only the organization's admin can turn SMTP AUTH on and that Sealwax tries again by itself, with no button. It comes after the sign-ins and before the sends that may have gone out ([DESIGN.md](DESIGN.md)).
- **Consequence:** the banner stays until a send gets through, after the admin's change and the next retry; an IMAP pass doesn't clear it. A Microsoft account whose token is refused this way is refreshed once first, as before. Tests: `smtp_auth_turned_off_waits_for_the_account` (`engine/src/smtp/submit/tests.rs`), and in the app the sidebar's words, the status mapping, the banner's order and its text. Not checked against a live tenant with SMTP AUTH turned off.


### ADR-015 amendment — a move's retry checks a match before deleting the source (2026-11-03)

**Status:** Accepted — the owner's word, 2026-11-03 ("Please go ahead with your suggestions": finish [PR #19](https://github.com/PixDevsApps/sealwax/pull/19) by @alauppe, with credit, in 1.1.5), after the review of 2026-10-22 asked for two stages batched per folder and no answer came by 2026-11-02.

**Found** (the PR): a move's retry took a target message with the source's Message-ID as proof that the earlier attempt had moved it, and deleted the source. Another message with the same Message-ID (a resent newsletter, a copy saved by another program) made Sealwax delete mail it had never moved; the old half-done-move test asserted that with a different message.

**Decision:** a Message-ID match is a candidate. A source that is still in its folder is deleted on its candidate's strength only if both have the same RFC822.SIZE and INTERNALDATE (one `UID FETCH` for the sources in the selected source, one for the targets after an EXAMINE; COPY and MOVE keep the internal date, RFC 3501 and RFC 6851) and then the same SHA-256 of the whole message, read through `BODY.PEEK[]` 64 KiB at a time for all of a folder's pairs per command, up to 16 MiB a message (`engine/src/imap/write/retry.rs`). Any other pair is moved again. The source is selected again, with its UIDVALIDITY checked, only when there was a candidate to check; a failed command stops the op before anything is deleted. A source already gone keeps its match by Message-ID, and copy and APPEND retries are unchanged. Andy's comparison and tests are kept; the stages, the batching and the fake server's size-and-date replies were added here.

**Consequence:** a retry after an interrupted move that finds candidates costs one EXAMINE and one SELECT more, a size-and-date FETCH per folder (per batch of UIDs), and for the pairs that pass, one `BODY.PEEK[]` FETCH per 64 KiB of the largest message in each folder, instead of two EXAMINEs and two whole downloads per message (`a_move_retry_checks_its_candidates_in_one_batch_per_folder`, `engine/tests/write.rs`). A server whose copy has another size, internal date or bytes gets a duplicate on every retry, the problem the Message-ID match was added for (S1); none is known, and Dovecot and Stalwart were not tried with this change. A message over 16 MiB that a retry finds is moved again rather than read.

### ADR-015 amendment — Empty Trash, and a folder's mail below its floor (2026-11-12)

**Status:** Proposed in [PR #35](https://github.com/PixDevsApps/sealwax/pull/35) by the contributor; accepted by the owner on 2026-11-13, the ADR-006 exception and, on 2026-11-14, the gated `keys.toml` binding included: the rule that emptying must mean empty, so mail the server holds below the sync window goes too and a folder emptied stays empty instead of recounting that mail at its next pass.

**Decision:** Mark Folder as Read's shape, one op kind wider.

- **The command.** **Empty Trash** on a `\Trash` folder's sidebar row's menu, first in that menu and on no other row, where the item is absent rather than insensitive. No palette entry and no main-menu item, and no default key (ADR-017): `keys.toml` may bind `empty-trash`, and the command takes its folder from what the list shows, so a bound key is enabled only while that is a `\Trash`, not while a search in it shows its results, and disabled everywhere else (not merely a no-op). It asks nothing first: the undo window is the confirmation, and the toast offers Undo. Each account's row acts on that account's folder alone, and the toast names the account. There is no Empty Junk.
- **The store** (`Store::empty_trash`, the batch kind `BATCH_EMPTY_TRASH`): an `Expunge` op for every row of the folder, hidden ones included (the `\Deleted` copies a server without UIDPLUS kept, a pending move's); before that, the rows another folder is moving here whose pending chain *lands* in the folder being emptied — a delete from the Inbox is a move into the Trash still waiting out its own undo window — get an `Expunge` op where their rows are, so one op deletes them for good and nothing goes through the folder first; and a row is skipped when its own pending chain already expunges it or takes it out of the folder, the fold starting from the row's own folder (`overlay::fold`: `expunge`, or its folder no longer the same). Then one folder-wide op for the server's messages below a windowed folder's `sync_floor`, which the store never downloaded and which its next pass would count below the floor again. That op is kind `EXPUNGE_BELOW` (5) and reuses `ops.uid` for the floor and `ops.below` for the count, so the schema is unchanged. Only where there is below-floor mail to delete: `count_below` fills `below_floor` for a windowed folder alone (`sync_floor > 1`), so a folder the store holds in full, and a local account's folder, queue no such op. `TOTAL_SQL` zeroes `below_floor` in the sidebar's total while the op waits, as `UNREAD_SQL` already hides the unread below for a folder marked read. At record time the folder's `below_floor` and `below_unread` go to 0 and its stored rows under the floor go with them, so the folder reads empty and its next STATUS confirms it. `undo` inside the window drops the ops and puts the rows and the below-floor counts back; after it, `Lost::Deleted` and `Lost::ExpungeBelow` say what can't come back, and a permanent refusal for the folder-wide op is `Refused::EmptyTrash`.
- **The server** (`write::delete_below`, run as a group of its own): `UID SEARCH UID 1:floor-1`, `\Deleted` on exactly those, then `UID EXPUNGE` of the same set where the server has UIDPLUS — and **one plain `EXPUNGE` of the folder where it has no UIDPLUS**, the first exception to S1's rule above: in a folder the user is emptying every `\Deleted` message is one they asked to delete, and leaving them flagged would bring them back as that folder's mail below its floor at the next pass.
- **A local account's** Trash empties at once and Undo reports the messages lost, as a local delete always has, and the raw messages its rows leave go to `blob_deletions` for an actor to take off the disk, as a local or POP3 account's other at-once ops put them. **A POP3 account** takes the same path, since the store counts it local for op queueing: its Trash empties at once with nothing queued and no folder-wide op, because a POP3 folder is never windowed and the store holds a row for every message it has ever downloaded. Its UIDL rows outlive the messages (`ON DELETE SET NULL`), which is what keeps the emptied mail from downloading again, and their copies still come off the server when the account's own policy reaches their day, since that choice reads the UIDL rows and not the messages.

**Consequence:** emptying a Trash on a server without UIDPLUS expunges the folder, so any other `\Deleted` message there goes with it; every one of those is a message Sealwax flagged `\Deleted` for an action the user asked for, and nothing else in the write module sends a plain EXPUNGE. A `keys.toml` key bound to `empty-trash` follows the folder the list shows: `refresh_commands` runs `ActionSet::set_applies` off `MessageList::scope()`, as Mark Folder as Read's does, so the action is disabled — its accelerator and its scoped key both inert — anywhere but a shown `\Trash` and while a search shows its results (Mark Folder as Read's rule too), and the app's `trash-key` self-test pins that. The below-floor path needs a windowed folder, so it lives in the store and engine suites rather than a self-test: `emptying_a_windowed_folder_deletes_the_mail_below_its_floor_too`, `an_emptied_folder_undone_or_refused_in_time_shows_its_mail_again`, `mail_loaded_below_the_floor_while_a_folder_empties_goes_with_it`, `a_local_folder_empties_at_once_and_its_mail_stays_gone` and `a_message_on_its_way_to_the_trash_emptied_before_the_move_never_lands_in_it` (`infrastructure/tests/store/ops_tests.rs`), `emptying_below_a_floor_expunges_only_the_mail_below_it`, `emptying_below_a_floor_without_uidplus_empties_the_folder_with_one_expunge` (`engine/tests/write.rs`) and `emptying_a_folder_below_its_floor_on_every_server` (`engine/tests/write_testbed.rs`, the real servers, both arms), `emptying_a_windowed_folder_deletes_what_lay_below_its_floor` (`engine/tests/ops.rs`), `emptying_a_pop3_accounts_trash_is_done_at_once_and_its_mail_never_comes_back` (`infrastructure/tests/store/pop3_tests.rs`) and `an_emptied_pop3_trash_empties_the_disk_and_the_servers_copies_still_go` (`engine/src/service/actor/pop3/tests.rs`); the app's menu, toasts and Undo in `tests/selftest/trash-empty.sealwax-test`.

### ADR-015 amendment — a delete for good's Undo is retired with the undo window (2026-11-14)

**Status:** Proposed in [PR #37](https://github.com/PixDevsApps/sealwax/pull/37) by the contributor, after his report on PR #35; accepted by the owner on 2026-11-14, with the focus rule added in review.

**Context:** the undo window runs from the command, but libadwaita keeps a toast up past its own timeout while it is hovered, pressed or has the keyboard focus inside it. A toast could so outlive the window still offering an **Undo** the store then refuses ("… deleted for good and can't be brought back").

**Decision:** a toast whose op deletes the mail for good — **Empty Trash**, and **Delete** in the Trash or where an account has no Trash, on a server account — has its **Undo** button retired as the window ends (`Notice::undo_expires`; `show_notice` hides the button, the toast stays readable). On a server without UIDPLUS the op only flags the message `\Deleted` and an Undo would still work, which the app doesn't know at queue time: the window is the contract either way. A move's or a flag change's Undo is left alone, since the store reverses a completed one, and so is a selection that mixes moves and deletes for good. `z` and Ctrl+Z still ask the store afterwards, which says what can't come back. When the retired button held the keyboard focus, the focus goes back to the message list, not on to the window's first button, so the list's keys keep working.

**The send's toast, the same day** (found in review, built by the project for 1.4.1): "Message queued" had the same gap, and there a click after the window did nothing at all, since the send is no longer the last action. Its **Undo** goes when the outbox's window ends, by the same rule and with the same focus handling (`AppState::retire_toast_button`, shared by both).

### ADR-015 amendment — lettre 0.11.24 from crates.io; the reply to the message's end checked by class (2026-11-17)

**Status:** Accepted — the owner's word, 2026-11-17 ("Please do it"), after lettre 0.11.24 came out the same day with four advisories, [GHSA-pmvc-x69f-5p9f](https://github.com/lettre/lettre/security/advisories/GHSA-pmvc-x69f-5p9f) among them (Sealwax's report of 2026-10-24), and [lettre/lettre#1168](https://github.com/lettre/lettre/issues/1168) closed.

**Context:** the vendored lettre 0.11.23 carried three changes (the amendments of 2026-10-13 and 2026-10-24). lettre 0.11.24 has all three in its own form: no limit of its own on a line, only the 100,000-byte cap on a whole reply, each read bounded by what is left of it, and a reply parsed in linear time. It also fixes a panic on an EHLO line of white space only ([GHSA-23wm-4vvw-r7p2](https://github.com/lettre/lettre/security/advisories/GHSA-23wm-4vvw-r7p2)), which reached Sealwax through `ServerInfo::from_response` at every connection, before STARTTLS on port 587 (Sealwax's own EHLO reading already passed such a line over). Its other fixes were covered by Sealwax's own code: replies sent before the TLS handshake (`Plain` in `engine/src/smtp.rs`, since ML-093), a bare CR or LF in a message (refused before sending), and the class of the reply to DATA (only 354 goes on). One wasn't: lettre's new check of the reply to the message's end is in its `send`, which Sealwax doesn't use, and lettre's `message` still takes any 2xx or 3xx as success.

**Decision:** Sealwax uses lettre 0.11.24 from crates.io, in the workspace, `fuzz/` and `archive/spikes/`; `vendor/lettre/` and its `[patch.crates-io]` entries are gone. The submitter takes only a 2xx reply to the message's end as sent; a 3xx can only answer another command, so the send is uncertain (`UnreadableReply`) and the connection is dropped, as for any reply it can't read. A reply line may now be as long as the whole reply (100,000 bytes), so the log's "a reply line longer than 16384 bytes" is gone; a reply over the cap is still "a reply longer than 100000 bytes". The tests for a line that never ends and a reply of many lines stay and pass on lettre's own code.

**Consequence:** lettre is updated by `cargo update` again. Sealwax's patches are now only imap-proto's and async-imap's.

### ADR-015 amendment — a Sent copy is never given up (2026-12-17)

**Status:** accepted with the audit of 1.8.1 (the user's word, 2026-12-17: fix its findings).

**Context:** a Sent copy was given up after five attempts, on a refusal, without a Sent folder or with unreadable bytes, and giving up deleted the message: with a full mailbox the sender's only copy was gone about half a minute after "Message sent", with one log line to say so.

**Decision:** the outbox lets a sent message go only when its copy is stored (`Appended`, `Filed`), the server keeps its own (`ServerSaves`) or the user says so (`Discarded`; `GaveUp` is gone). A copy the server or the account won't take (a full mailbox, a refusal, five answers without a reason, no Sent folder, unreadable bytes) is kept and tried again every half hour, and each failure sends `Event::SentCopyWaiting` with why; lost connections back off as before and say nothing. The app holds the reason for the session, as for an uncertain send; a copy left from an earlier session shows without one, once its retry lies half an hour or more after the send or it has failed for that long (`OutboxEntry::copy_delayed`), so nothing just sent flashes. It shows a banner after the uncertain sends: Choose… offers Try Saving Again (the copy due now, then `OutboxQueued`; it can be reached until it is stored), Save to a File… (the bytes as `.eml`), Don't Keep It and Later, and with several of them Next Message and "Message 1 of 3" (the user, 2026-12-17). Each answer goes by the draft's id, and one stored while the question was open says so. `OutboxEntry` carries the kept bytes' key. POP3's filing into the local Sent folder follows the same rule. Whether the server keeps its own copy is recorded when the send starts (`outbox.copy_state`), since the account may send through another server by the time the copy is due. No schema change.

**Consequence:** after a restart the banner comes back with the next attempt, up to half an hour later, not at once.

### ADR-015 amendment — what is synced to the disk before its reply (2026-12-17)

**Status:** accepted with the audit of 1.8.1 (the user's word, 2026-12-17).

**Decision:** the store's commits use `synchronous=NORMAL` and reach the disk at the next checkpoint, so a power cut may undo the last of them. Three now wait for the disk, since a server or the next start acts on them in a way that can't be taken back: a send's start (as before), Undo of a send, and a POP3 download's batch, whose mail an account with `leave_on_server = false` deletes from the server next. `infrastructure/tests/synced.rs` counts the syncs.

### ADR-015 amendment — ids aren't given again (2026-12-17)

**Status:** accepted with the audit of 1.8.1 (the user's word, 2026-12-17).

**Context:** SQLite gives a new row the highest id there is plus one. Once the newest message or draft was gone, the next one took its id, and with it what the app held by that id: a quick reply's unsent text, the remote images allowed, a draft's editor.

**Decision:** the writer keeps the highest message and draft id whose row went since the store opened (a temporary table and two temporary triggers) and gives the next row an id above it. No schema change: what the app holds by id doesn't outlive the session. **Alternative:** `AUTOINCREMENT`, which needs both tables rebuilt in a migration.

## ADR-016 — Conversation threading (2026-10-04)

**Status:** Proposed.

**Decision:** threads from References and In-Reply-To with union-find aliases (a parent can arrive after its reply), duplicate Message-IDs merged (Gmail labels, copies to yourself), Outlook `Thread-Index` honoured, Gmail `X-GM-THRID` used only as a hint. Never group by subject alone. Threads over 100 messages collapse their middle.

**Consequence:** property tests cover out-of-order arrival and merges.

### ADR-016 amendment — S3 results (2026-10-04)

The Message-ID alias table and thread merges work at 100k messages (40,548 conversations): a parent arriving late joins its thread, threads merge, duplicates collapse, and the counts the writer maintains match a full recount (kept as a test). The first 100 of 24,844 conversations in a folder load in ≤ 3 ms cold. Not yet exercised: Outlook `Thread-Index`, the Gmail thread-ID hint, and collapsing threads over 100 messages.

S1 (2026-10-04) confirmed the inputs on the testbed: Message-ID, In-Reply-To and References all come from the header sync, and duplicate Message-IDs do occur. Gmail's and Outlook's own thread headers are still unverified.

### ADR-016 amendment — threading as built (M1, 2026-10-04)

Built in M1: union-find over `thread_aliases` (every Message-ID, In-Reply-To and References entry, per account); merges go into the largest thread and are reported in change events; a thread's size counts each Message-ID once. Not built yet: Outlook's `Thread-Index`, the Gmail thread-ID hint, collapsing threads over 100 messages, and per-folder conversation rows.

### ADR-016 amendment — Outlook's Thread-Index and the property tests (M3, 2026-10-05)

Built in M3.
- **Thread-Index honoured:** the 22-byte header block of a valid `Thread-Index` (base64; reserved byte 0x01, a time, a non-zero GUID, whole 5-byte reply blocks) is filed per account as one more alias beside Message-ID, In-Reply-To and References, so Outlook replies without References join their conversation. Malformed values are ignored. Stored in `messages.thread_index` (schema v3). Unverified against real Outlook and Exchange mail.
- **Gmail's X-GM-THRID isn't used,** by the user's decision of 2026-10-04 (no Gmail-specific work). Gmail mail threads by its headers.
- **Removals never split a conversation:** its aliases stay until its last message goes, so a moved message rejoins it and a merge outlives the message that caused it.
- **Checked:** a property test (64 cases per CI run; 5,000 passed once) ingests random corpora over three accounts in any order and batch size, with resends, expunges and moves, and compares the conversations and their sizes with the connected components of the alias graph. `Store::check` verifies that every threading key of every message aliases its conversation.
- Still not built: collapsing threads over 100 messages and per-folder conversation rows (ML-057).

### ADR-016 amendment — the conversation view is the reader's (M5 start, 2026-10-06)

**Status:** Accepted — user decision at M5's start, 2026-10-06 ("Reader shows conversation").

**Decision:** the message list keeps one row per message, with the conversation's size on the row (M1). Selecting a row shows the row's whole conversation in the reader: older messages collapsed to one line, unread messages and the latest expanded, the middle of a conversation over 100 messages collapsed (ML-057). Triage keeps acting on the selected messages (M4).

**Alternative rejected:** one list row per conversation (Gmail's grouping), which would rework the store's views, counts, sections and change events at 100,000 messages and make triage act on whole conversations; about 4–6 days more.

**Consequence:** "per-folder conversation rows", listed as not built in the M1 and M3 amendments above, aren't built in 1.0.

### ADR-016 amendment — the conversation view as built (M5, 2026-10-06)

`Store::conversation(id)` reads the selected message's conversation in one snapshot, oldest first: rows a pending move or expunge or `\Deleted` hides are left out (never the selected one); copies of one Message-ID show once (the selected copy, else Inbox, Archive, All Mail, Sent, other folders, Drafts, Junk, Trash); the Trash and Junk show only when the selected message is there. The reader expands the selected message, the unread ones and the latest; over 100 messages it keeps the first, the latest 10 and the expanded ones and folds the rest into "N earlier messages", revealed 50 a click. Messages arriving while it is shown join as unread rows. The list's conversation size still counts every message of the conversation (a design question at the gate). Threads over 100 messages are folded by the reader, which this ADR's "collapse their middle" asked for.

### ADR-016 amendment — the order of a conversation's messages (2026-10-11)

The user's word (2026-10-11, "build #5 and #3", on [issue #3](https://github.com/PixDevsApps/sealwax/issues/3)): `config.toml`'s `[reader] conversation_order` is `"oldest-first"` (the default, as before) or `"newest-first"`. Only the screen turns: `Store::conversation` and the page's model stay oldest first (folds, "N earlier messages", which messages expand), and the page puts each row, card and revealed or newly arrived message in the turned place (`Page::place`). Newest first, the quick reply sits under the subject, above the latest message, and still answers the same message; Next and Previous Message in Conversation (`n`, `p`) go down and up the screen, so Next goes to older messages. A change applies at once: the shown conversation is shown again, scrolled to the selected message.

### ADR-016 amendment — Group by Conversation: one list row per conversation (2026-11-17)

**Status:** Accepted — the owner's answers of 2026-11-17 on [issue #4](https://github.com/PixDevsApps/sealwax/issues/4) (one row per conversation in the list, asked for on 2026-10-11 and again on 1.3.0): a third Group by; the commands on a conversation's messages in the view; the newest sender on the row. This reverses the M5 start amendment's "per-folder conversation rows aren't built in 1.0" for after 1.0, as an option; the plain list stays the default.

**Decision:**
- **Group by Conversation** (`group-by-conversation`, the command palette, no key) is a mode of the message list beside Group by Sender and Domain ([ADR-023](#adr-023--group-by-sender-and-list-unsubscribe-2026-10-29)), on any folder and on All Inboxes, remembered with the window's layout (`group_by = "conversation"`). The list shows one row per conversation (`thread_id`) with a message in the view, from its newest message there: the sender, time, subject and preview as a message row shows them, the conversation's size (`threads.message_count`, as rows show it), the unread dot and bold text while any of its messages there is unread, the star while one is starred, the clip while one has attachments; newest first in the plain list's date sections; in the Inboxes, a conversation whose newest message's sender or domain is pinned leads by the Pinned section's rule ([ADR-024](#adr-024--pinned-senders-2026-10-31)). A search shows messages, ungrouped.
- **The chips choose conversations** (those with an unread, starred or attached message in the view), but a row counts, and a command takes, all of the conversation's messages in the view, so a command never splits a conversation. (Group by Sender and Domain keep the chip's filter on their commands.)
- **Selecting a row shows the conversation in the reader** from its newest message in the view, as selecting that message does: its unread messages expanded and marked read, `n`/`p` inside it; `j`/`k` go from conversation to conversation, and the reader's "n of N" counts conversations. The same conversation selected again (new mail in it, its counts read again) isn't shown again: new mail joins it in place.
- **Commands** ([ADR-023 amendment](#adr-023-amendment--a-group-takes-the-mail-commands-2026-10-30)'s group commands): Archive, Delete, Move to Junk, Move to…, Mark as Read and Mark as Unread act on the conversation's messages in the view (the user's replies in Sent stay there), with Undo; the toast names the scope ("Archived 3 messages of the conversation"). Star takes only the newest message there; Reply, Reply All, Forward and Forward as Attachment the newest message, or the one the user is on in the reader; Pin Sender and Pin Domain the newest message's sender; Unsubscribe the conversation's newest message with the header.
- **At most 5,000 conversations** an answer, the newest, as for groups; a line under the list says so and points to search.
- **A Group by menu in the list** (the owner, the same day: "yes, I want a button in the list", then the menu over a single Conversations toggle): a menu button at the end of the filter chips lists Don't Group, Conversation, Sender and Domain and ticks the one shown. The four Group by commands become toggles, on for the list's grouping (choosing the chosen one leaves it chosen), so the menu and the palette tick it; before, the chosen one was greyed out.

**Reason:** the Group by machinery (the store's grouping query, the groups list in sections with its in-place updates, a selected group taking the mail commands with Undo) is what one row per conversation needs; reusing it costs far less than the M5 start's 4–6 days for conversation rows in the paged views, and leaves the views, their change events and triage untouched. Commands in the view keep what a folder shows the user's and never reach folders the list doesn't show.

**Alternatives:** a separate Conversations switch combining with Group by Sender or Domain; conversation rows in the store's paged views (no 5,000 cap, but a rework of the views, counts, change events and triage); commands on every message of the conversation in every folder, Sent included (Gmail's labels); the conversation's participants on the row instead of the newest sender.

**Consequences:** no schema or engine change. Measured on the 100,000-message fixture Inbox (`sealwax-fixtures bench-groups`, TESTING.md 2026-11-17): the grouping reads in about 133 ms warm and 1.1 s cold, as Group by Sender does (147 ms, 1.2 s), on the store's reader thread; it runs again 300 ms after each change while the list is grouped, as Group by Sender's does. A folder with more than 5,000 conversations lists only the newest 5,000.

## ADR-017 — Keymap: scoped one-key shortcuts under Omarchy rules (2026-10-04)

**Status:** Proposed.

**Decision:** Gmail-style one-key shortcuts (`j`/`k`, `e`, `#`, `r`, `a`, `f`, `c`, `s`, `/`, `g` `i`…) are handled by the list and reader widgets, not as application accelerators, so text fields keep their letters (Stet's ADR-009 amendment found that app accelerators run before the focused widget). Ctrl shortcuts and the command palette (F1 / Ctrl+Shift+P) cover everything. Stet's audit applies, enforced by tests: nothing with SUPER; nothing that needs AltGr on US or Norwegian layouts (no `[ ] { } @ $ | \`); `#` and `/` (Shift+3 and Shift+7 on Norwegian) get unshifted alternatives (Delete, Ctrl+F); every F-key action has a non-F-key; avoid Ctrl+Space, Ctrl+Shift+U, Ctrl+Alt+Shift+U, Ctrl+Alt+P, Ctrl+Alt+F* and Alt+Tab.

**Consequence:** the keymap is data in `keys.toml`; the audit tests run in CI.

### ADR-017 amendment — the keymap as built in M1 (2026-10-04)

**Status:** built in M1 (ML-022); the keys DESIGN didn't list are proposed and wait for the user at the M1 gate.

- **One rule places every key:** keys with Ctrl or Alt, and F-keys, of App and Window actions are application accelerators (anywhere); every other key, and every key of List, Reader and Composer actions, is scoped to those widgets, after the focused widget. The message commands' Ctrl alternatives are therefore scoped too, and the composer keeps Ctrl+Z.
- **Sequences:** two-key sequences (`g` then `i`) wait 1.5 s.
- **The audit:** one function checks the defaults and `keys.toml` against xkeyboard-config's `us(basic)` and `no(basic)`. On Norwegian, `\` and `|` need no modifier.
- **Proposed keys:**
  - `h` for Keyboard Shortcuts (`?` and Ctrl+? need Shift on both layouts);
  - Ctrl+, for Preferences;
  - Ctrl+Q for Quit;
  - Ctrl+Alt+R and F5 for Refresh;
  - Ctrl+Shift+S and F9 for Toggle Sidebar.
- **Accepted** (user decision at the M1 gate, 2026-10-05, "Accept as proposed"): the proposed keys, and the scoped Ctrl alternatives of the message commands.

### ADR-017 amendment — the list's own keys accepted (M4 gate, 2026-10-06)

Accepted by the user at the M4 gate ("Keep all four", 2026-10-06). Beside the registry, as the message list's own keys (no `keys.toml` name, like GtkListView's Down and Up): Shift+`j` and Shift+`k` extend the selection as Shift+Down and Shift+Up do; Escape leaves the select mode; Menu and Shift+F10 open a sidebar folder's menu. GtkListView's Ctrl+A is swallowed (rows not loaded have no ids). The keyboard pass on the US and Norwegian layouts was approved headless (`triage-keys` and M1's audit); the live pass stays a P1 follow-up. *(Done 2026-10-06: the user's own live pass, "Keyboard pass approved".)*

### ADR-017 amendment — M5's keys accepted (M5 gate, 2026-10-06)

Accepted by the user at the M5 gate ("Ctrl+U: Show Original", "Ctrl+S: Save as .eml", "n / p in conversations", 2026-10-06), beside Print's Ctrl+P from the approved mock. Show Original takes Ctrl+U and Save as .eml Ctrl+S, scoped to the list and the reader like the other message commands' Ctrl keys (the composer's own Ctrl+U, ADR-014, is in another scope). Two registry commands are new: Next Message in Conversation (`n`) and Previous Message in Conversation (`p`), in the list and the reader; `j` and `k` stay the list's next and previous. All four keys pass the audit (no AltGr, unshifted on US and Norwegian). Expand and Collapse All Messages, Show Images and Always Show Images from This Sender keep no default key.

### ADR-017 amendment — M6's keys accepted (M6 gate, 2026-10-06)

Accepted by the user at the M6 gate ("Keep both", 2026-10-06): Paste as Plain Text takes Ctrl+Shift+V in the composer (Move to…'s Ctrl+Shift+V is in the list's and the reader's scope), and Open Reply in Composer takes the approved mock's Ctrl+Shift+E in the reader (IBus uses it for emoji typing; fcitx5, Omarchy's input method, doesn't by default). The composer's other keys are the approved mock's (Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+K, Ctrl+Z, Ctrl+Enter) and ADR-014's (Ctrl+Shift+Z and Ctrl+Y for redo). No Close Composer command: Hyprland's own close closes a composer and keeps its draft. Quick Reply, Edit Draft, Attach File…, Add Cc and Bcc, Discard Draft, the other formatting commands and Make Sealwax the Default Mail App… keep no default key. Enter, `o` and a double click on a message of a Drafts folder open it in the composer (the user's choice at the same gate, "Open in the composer").

### ADR-017 amendment — M7 adds no keys (M7 gate, 2026-10-07)

**Status:** Accepted at the M7 gate (the user's delegation, 2026-10-07). No registry key was added: Rebuild Search Index and Start Sealwax at Login have none. The search field's own keys while its suggestions show (Down, Up, Tab, Enter, Escape; Down with them closed lists the operators) are the field's, as the composer's recipient suggestions are. The notification actions aren't registry commands.

### ADR-017 amendment — M9's keyboard behaviour accepted (2026-10-07)

**Status:** Accepted — user decision, 2026-10-07 ("Keep all as built (Recommended)").

M9's accessibility pass added no key; these behaviours stay as built: Tab in the composer's body moves to Send and Shift+Tab to the toolbar (no tab character); the folder list and the message list are one Tab stop each, with Up and Down inside, and the rows of the palette and Move to… are none (their field keeps the focus and the row is announced); a plain-text body's links are reached with Tab and opened with Enter; the recipient chips' × are Tab stops; Go to Starred turns on the Starred chip (there is no Starred folder); the composer's Tab order is the visual order (From, Attach, Discard, To, Cc · Bcc, Subject, the toolbar, the body, Send). Go to Inbox, Starred, Sent and Drafts and Back to List now run with the keys the registry already had.

### ADR-017 amendment — Edit Account has no default key (2026-10-08)

Edit Account (the user's UI tweak, 2026-10-08) is in the palette and the main menu with no default key, as Add Account and Remove Account; `keys.toml` can bind one. Its colour swatches' Left, Right, Up, Down, Home, End, Space and Enter are the radio group's own, as the setup assistant's are.

### ADR-017 amendment — the folder list's heading keys, proposed (2026-10-08)

Built with the UI tweaks of 2026-10-08, for the user's decision: account headings are rows of the folder list, reached with Up and Down; on one, Enter or Space folds or opens the account, Left folds and Right opens it (the tree convention), and Menu or Shift+F10 opens its menu (Edit Account), as on folder rows. No registry command or key was added; dragging the borders has no keyboard way.

### ADR-017 amendment — the docked composer adds no key (2026-10-08)

The composer docked in the main window (ADR-014's amendment of 2026-10-08) adds no registry command and no key: Minimize, Expand and Close are buttons in the card's header, reached with Tab. The Composer scope's keys are unchanged. M6's note that Hyprland's close closes a composer no longer applies; its Close button does. Escape in a card does nothing, as in the composer window, and no longer reaches the main window. Keys for the card (closing it, moving between it and the mail) are the user's decision and none was proposed yet.

### ADR-017 amendment — Menu and Shift+F10 open a message's menu (2026-10-09)

**Status:** Accepted — user decision, 2026-10-09 ("Keep", answering whether Menu and Shift+F10 should open a message row's right-click menu). They are the message list's own keys, as on the folder list's rows, not registry commands. The five rules commands and the three folder commands have no default keys; `keys.toml` can bind them. The folder list's heading keys (2026-10-08) remain a proposal.

### ADR-017 amendment — Close Composer on Ctrl+W (2026-10-19)

**Status:** Accepted — user decision, 2026-10-19 ("Yes, add a Close Composer command (save and close) on Ctrl+W."), after a user asked on Reddit for a key to close the composer. A new Composer command, **Close Composer** (`close-composer`), saves the draft and closes the card as its Close button does (a new draft closed before anything was typed is discarded), with **Ctrl+W**, which no other command had. It works from the fields and the body, as the composer's other keys do; the Close button's tooltip names it. Escape in a card still does nothing (the 2026-10-08 amendment): it is too easy to press by accident. This replaces M6's "no Close Composer command".

### ADR-017 amendment — the folder list's heading keys accepted (2026-10-19)

The owner accepted the 2026-10-08 proposal on the sign-off sheet (2026-10-19): on an account's heading in the folder list, Enter or Space folds or opens it, Left folds, Right opens, and Menu or Shift+F10 opens its menu.

### ADR-017 amendment — keys for issues #10 and #12, a small set, proposed (2026-10-19)

The owner chose "a small set for 1.0" on the sign-off sheet (2026-10-19), with the exact keys to approve before anything is built. Proposed: `l` also opens the message (Open Message, with Enter and `o`); Scroll Message Down and Scroll Message Up, half a page, from the list and the reader, on `d` and `Shift+D` (or `Ctrl+D` and `Ctrl+Shift+D`; the latter opens GTK's inspector where its key is on); Go to All Inboxes on `g a`; Go to Account 1 to 9, that account's Inbox in the sidebar's order, on `g 1` to `g 9`. The letter hints over the sidebar wait for after 1.0. Nothing is built until the owner answers.

### ADR-017 amendment — the keys for issues #10 and #12 accepted and built (2026-10-19)

The owner accepted the proposal above on the sign-off sheet (D12, 2026-10-19), as proposed: `l` also opens the message (Open Message: Enter, `o`, `l`); Scroll Message Down and Up on `d` and `Shift+D`, half the column, from the list and the reader (`scroll-message-down`, `scroll-message-up`); Go to All Inboxes on `g a`; Go to Account 1 to 9 on `g 1` to `g 9` (`go-to-account-N`), the Inbox of the sidebar's account in that place, nothing for a place no account fills. The palette lists them under Navigation. The letter hints over the sidebar wait for after 1.0. Tests: the registry's (`the_design_keymap`, `the_go_to_sequences_resolve`), `go_to`'s `account_inbox`, `triage-keys` (`l`, `g a`, `g 1`, `g 9`), `reader-conversation` (Shift+D twelve times to the top, `d` down, Shift+D up).

### ADR-017 amendment — window keys across the panes, the toolbar one Tab stop (2026-12-09)

**Status:** Accepted — the owner's word, 2026-12-09 ("Accept both"), on @eliasfaltin's PRs [#61](https://github.com/PixDevsApps/sealwax/pull/61) and [#62](https://github.com/PixDevsApps/sealwax/pull/62).

- **One-key shortcuts of window and application commands work across the panes.** The one-key and other scoped keys of App and Window commands (New Message's `c`, Search's `/`, the go-to sequences, Keyboard Shortcuts' `h` and `?`) are also handled on the main window's panes, in the bubble phase, so they work with the focus on the folder list, a pane's bar or an empty reader, not only in the list and the reader. The decision's reason still holds: a text field inside the panes (search, the quick reply) takes its letters first, and composer cards and dialogs are outside the panes. Message commands' keys (`j`, `k`, `e`, `#`, Enter, Space…) stay the list's and the reader's. A key a widget inside takes (the folder list's Down or Right) between a sequence's two keys ends the sequence, as in the list: every scope's sequence watch now runs in the capture phase. At start the focus is in the message list.
- **The composer's formatting toolbar is one Tab stop** (WAI-ARIA's toolbar pattern, as the colour swatches): Tab reaches the button last used there (the paragraph style at first), and Left and Right (wrapping), Home and End move between its sensitive buttons; while the style menu is open its own keys apply. When that button turns insensitive (Undo with nothing left to undo), the stop moves to the first sensitive one. Screen readers hear a toolbar. This changes the M9 amendment's composer Tab order: From, Attach, Discard, To, Cc, Bcc, Subject, the toolbar, the body, Send.
- **Cc and Bcc are two buttons** ([PR #64](https://github.com/PixDevsApps/sealwax/pull/64)) in the To row, each showing both fields and focusing its own; Add Cc and Bcc (the palette) focuses Cc as before. No key was added.

## ADR-018 — Logging and privacy (2026-10-04)

**Status:** Accepted — plan approval, 2026-10-04.

**Decision:** logs never contain message bodies, subjects, addresses, folder names, tokens or protocol traces; AUTH lines are always redacted. Development and spikes never put the user's email address or personal data in network requests.

**Consequence:** log statements use account ids and counts. A test greps captured logs from the testbed suites for addresses and secrets.

### ADR-018 amendment — third-party trace logs (2026-10-04)

S1 found that async-imap's trace logging prints the LOGIN password. The engine therefore caps the log level of third-party protocol crates (`async_imap`, `imap_proto`, `lettre`, `rustls`, `hickory`, `reqwest`, `zbus`) at `warn` whatever `RUST_LOG` asks for, and the log-grep test runs the testbed suites at trace level to prove no credential, token, address or folder name appears.

### ADR-018 amendment — the caps and autodetect's requests as built (M2, 2026-10-05)

Built in M2.
- **Caps:** `infrastructure::logging` holds `async_imap`, `imap_proto`, `lettre`, `rustls`, `tokio_rustls`, `hickory`, `reqwest` and `zbus` at `warn` with a `Targets` filter beside `RUST_LOG`'s, so no directive lifts them; they weren't capped before M2. The log-grep test (`engine/tests/log_grep.rs`) runs M2's testbed flows at trace level, with a control that proves async-imap's AUTHENTICATE line reaches the log without the caps.
- **Autodetect's requests:** the full address goes only to `https://autoconfig.<domain>/` as the `emailaddress` parameter; the ISPDB, MX, SRV, CNAME and the MX operator's autoconfig carry the domain only. HTTPS only. Redirects are followed at most three times, to the same host or inside the requested domain, and never when the target would carry the address to a host other than the one first asked (checked after percent-decoding). One hickory resolver serves DNS, HTTPS and the TLS checks, and a host with a non-public address is neither fetched nor probed; environment proxies aren't used, so that check always applies. The User-Agent is generic. The TLS check sends only CAPABILITY, STARTTLS and `EHLO [127.0.0.1]`. Error texts that might quote a URL are dropped, and logs carry only the winning source's name and the time. Measured 2026-10-05: 2,711 requests in five runs, 0 violations.

### ADR-018 amendment — the HTML parser capped (M6, 2026-10-06)

`html5ever`, `markup5ever`, `html2text` and `mail_builder` are capped at `warn` like the protocol crates: html5ever's debug output carries the text it parses, and the log grep caught a draft's body in it while the MIME builder made the plain part. The default `info` filter never showed it; `RUST_LOG=debug` would have, in the reader too.

### ADR-018 amendment — the caps as built, and no Referer in autodetect (M9, 2026-10-07)

- **Caps as built:** `infrastructure::logging::CAPPED` holds 15 crates at `warn`: `async_imap`, `imap_proto`, `lettre`, `rustls`, `tokio_rustls`, `hickory`, `reqwest`, `hyper`, `hyper_util`, `h2`, `zbus`, `html5ever`, `markup5ever`, `html2text` and `mail_builder` (the amendments above named all but `hyper`, `hyper_util` and `h2`).
- **No Referer:** reqwest sent the previous URL, query and all, as the Referer of every redirect it followed, so a redirect the policy allowed (to another host inside the user's domain, without the address in its URL) still carried the address to that host in a header. Autodetect's client now sends no Referer (`.referer(false)`), found by M9's security review. The test reads the client's configuration; no real redirect was observed.

### ADR-018 amendment — panics reported without their message (M9, 2026-10-07)

`logging::init` installs a panic hook: a panic located outside Sealwax's own sources (a dependency's or the standard library's code) is reported on stderr by thread and place only, as its message may quote what was being parsed (imap-proto's names a character of the server's reply); Sealwax's own panics keep Rust's report. An actor's panic is logged with the account's id and a count.

### ADR-018 amendment — autodetect's User-Agent is `Sealwax` (2026-10-21)

**Status:** Accepted — the owner's answer on the sign-off sheet (D22, "Sealwax", 2026-10-21), then "Please start the work on whats signed off".

Autodetect's requests (the domain's autoconfig, the ISPDB, the MX operator's autoconfig) say `User-Agent: Sealwax`, without a version, instead of development's placeholder `mail-dev (automated)`. Check for Updates already said `Sealwax`; the Microsoft sign-in's requests keep `Sealwax/<version>`. A version would help a server's admin but tells every domain asked which Sealwax the user runs. The test harnesses' own requests (the corpus fetch, the testbed's Mailpit) keep their generic one.

## ADR-019 — Corner radius follows Hyprland (2026-10-04)

**Status:** Proposed; the DESIGN gate decides.

**Decision:** `corner_radius = "auto" | <px>` in `config.toml`. `auto` reads `decoration:rounding` from `hyprctl -j getoption` at start and after theme changes, as omarchy-shell does (0 on stock Omarchy, 8 on this machine); outside Hyprland it is 0.

**Reason:** stock Omarchy is square (Stet chose square chrome), while the inspiration designs and this desktop are rounded. Following the compositor matches both.

**Alternative:** always square, as Stet. The DESIGN mock shows both.

### ADR-019 accepted — corners follow Hyprland (2026-10-04)

**Status:** Accepted — user decision at the DESIGN gate, 2026-10-04, approving the mock's layout with corners that follow Hyprland's rounding (`corner_radius = "auto"` by default, a px value in `config.toml` to override).

### ADR-019 amendment — small radius and round avatars (2026-10-04)

Built in M1:
- rows, cards, the compose button and surfaces take `corner_radius`;
- chips, folder rows, icon buttons and controls take three quarters of it;
- avatars and circular buttons are round while corners are rounded, and square at 0.

`hyprctl` is skipped without `HYPRLAND_INSTANCE_SIGNATURE` and reread with every theme change.

## ADR-020 — Folders and rules: Sieve run by Sealwax (2026-10-09)

**Status:** Accepted — user decision, 2026-10-09 ("In Sealwax (Recommended)", "Create, rename, delete (Recommended)"); the design is built in parts A1, A2, B1 and B2.

**Decision:**
- **Folders:** New Folder (or Subfolder), Rename Folder and Delete Folder, online only, on the account's command connection: IMAP CREATE, RENAME and DELETE with SUBSCRIBE and UNSUBSCRIBE; local folders for POP3 accounts. The store follows in the same session (a rename keeps the messages). Delete always asks, with the number of messages. The sidebar shows subfolders as a foldable tree.
- **Rules are Sieve** (RFC 5228) with `fileinto`, `copy`, `imap4flags`, `environment` and `imapsieve`'s `imap.mailbox`; one script per account in `$XDG_CONFIG_HOME/sealwax/rules/<account key>.sieve`, written by the Rules dialog in Roundcube's `# rule:[…]` form and editable by hand. **Sealwax runs it** on new mail in the Inbox and in Junk and on request for a folder; its actions are ops in the op queue (ADR-015). Spam rules are an "always junk" list (to Junk with `$Junk`) and a "never junk" list that brings mail from Junk back to the Inbox with `$NotJunk`.
- No new keys (ADR-017); the commands are in the palette and the right-click menus of folder rows, account headings and message rows.

**Reason:** the user asked for industry standards; Sieve is the standard language for mail rules, and Roundcube's comment form is the most common editor's. Running it in Sealwax works on every account, Outlook.com and POP3 included, where ManageSieve would cover only servers that have it and could replace a script another program made.

**Alternatives:** ManageSieve upload (RFC 5804), alone or beside the local run (rules running while the computer is off; not on Outlook.com) — Later, a new user decision; a Sealwax-only rule format (Thunderbird's way) — not a standard.

**Consequences:** rules run only while Sealwax runs (background mode is on by default) and see headers, not bodies; a header beyond the stored ones costs one header fetch for the new messages. The pure language lives in `domain::sieve`, the file in `infrastructure`, the run in `engine`.

### ADR-020 amendment — the Sieve subset as built (2026-10-09)

`domain::sieve` (A2): a hand-written parser for RFC 5228's whole grammar; a checker for the subset — `require` (`fileinto`, `copy`, `imap4flags`, `environment`, `imapsieve`, and the two comparators' names), `if`/`elsif`/`else`, `stop`, `keep`, `fileinto` (`:copy`), `discard`, `addflag`/`setflag`/`removeflag`; tests `address` (on address headers only), `header`, `exists`, `size`, `allof`, `anyof`, `not`, `true`, `false`, `hasflag`, `environment` (`imap.mailbox` only; other items are false); `:is`, `:contains`, `:matches`; `i;ascii-casemap` and `i;octet` — refusing everything else by name; and an evaluator. Decided while building: flags start as the message's own (RFC 6785) and each delivery reports its own change to add and remove; `fileinto` of the arrival folder is a keep; `:flags` on `keep`/`fileinto` is refused (use `addflag` first); `\Deleted` can't be set and flags must be IMAP keywords; scripts are at most 1 MiB and nest at most 32 levels. The rules model writes Roundcube's form with the actions in a fixed order (flags before `fileinto`), "From is/begins/ends/matches" as `address` and "contains" as `header`, the junk actions removing the opposite keyword as triage does; the never-junk section is always written first and ends with `stop`, always junk next, each under a `# Sealwax: …` marker. Reading back takes a rule only when writing it again gives the same commands; the rest stays as hand-written text in place. Folder names are the store's decoded full names, as `fileinto` takes them. Merged as `13daab0`; CI on `main` 1,422 passed, 0 failed.

### ADR-020 amendment — folders as built (A1, 2026-10-09)

Built in part A1. New Folder (New Subfolder on a folder), Rename Folder and Delete Folder are registry commands without keys, in the palette (on the folder shown), the folder row's menu and, for New Folder, the account heading's menu; items that don't apply are insensitive with the reason. The app checks a typed name before anything is sent (`domain::folders::check_name`: not empty, no delimiter, no `*` or `%`, no control character, not a sibling's in any case, not a name Sealwax hides) and the engine checks it again. `Command::ChangeFolder` runs on an IMAP account's command connection, online only (waiting changes are answered offline when the connection goes), as CREATE + SUBSCRIBE, RENAME + SUBSCRIBE of the new names + UNSUBSCRIBE of the old, DELETE deepest first (the server's own subfolders included) + UNSUBSCRIBE; the server's refusals reach a toast in its words through `ServerText`, never the log. The store follows before `Event::FolderChanged`: the list read again after CREATE and DELETE, the folders renamed in place after RENAME (`Store::rename_folders`, keeping messages and sync state). A POP3 account's local folders change at once. Role folders and folders holding one can't be renamed or deleted; `\Noinferiors` folders get no subfolders. NAMESPACE (RFC 2342) isn't sent: imap-proto 0.17 can't parse its reply, which would break the connection; new top folders go under INBOX where every other folder is under it, else at the top. The sidebar shows subfolders under their folder, a level a step, foldable (Left and Right, the folds in `layout.toml`'s `[folded]`), with levels and expanded states for screen readers; More folders in name order. Verified against the fake IMAP server and on the testbed (Dovecot, its IMAP4rev1-only variant and Stalwart); not against Outlook.com or a server with an `INBOX.` namespace. Merged into `main` with the rules (B1) already there; a rule's `fileinto` of a renamed folder keeps the message until the rules follow the new name (B2).

### ADR-020 amendment — the rules on new mail as built (B1, 2026-10-09)

The engine runs an account's script on the mail its passes report as new in the Inbox or Junk, IMAP and POP3, after Sealwax's own moves are taken out and before `Event::NewMail`; a message a rule moves to Junk or Trash isn't new mail, one it files elsewhere still is; mail rescued from Junk into the Inbox doesn't notify (its arrival in the Inbox is Sealwax's own move). The first pass's backlog is never run. Tests see the stored headers (From, To, Cc, Reply-To, Subject, List-Id, Message-ID, In-Reply-To, References); when the script names another, the messages' full headers come from the stored original or one `UID FETCH … BODY.PEEK[HEADER]` on the body connection (`domain::message::header_fields`: unfolded and RFC 2047-decoded), and a message whose headers can't be had runs on the stored ones. What the script decides becomes one move (the first `fileinto` without `:copy`), copies for the rest, flags, or a move to Trash for `discard`; a `fileinto` of a folder the account lacks is a keep (RFC 5228 section 4.1); keywords outside Sealwax's flags are left out and counted in the log. `Command::ApplyRules` runs the script on a folder's stored messages as if they arrived there (`Event::RulesApplied` with the number changed). The script is compiled once per change of its file, and a file that can't run is reported once per change and runs nothing.

### ADR-020 amendment — the rules in the app as built (B2, 2026-10-09)

Five registry commands without keys, at the registry's end in a new Rules category: Rules… (the main menu, the palette, the account heading's menu), Create Rule from Message…, Always and Never Junk Messages from Sender (on the selection, one sender, one account with a key), Apply Rules to This Folder (the palette on the folder shown, the folder row's menu, the Rules dialog). The message row gets a right-click menu (Menu and Shift+F10 as the list's own keys) whose items run the registry's commands on the row clicked, selected first, or on the selection it is in. The Rules dialog (`adw::Dialog`) lists one account's rules with a summary, a switch, Move Up/Down, Edit and Delete (Undo), the always- and never-junk senders, Apply to Folder…; hand-written Sieve stays in place as "Written by hand" with "Edited by hand" and Open File, and a file that can't be read is shown with where and why and nothing else. The editor's Save waits for `Rule::validate`. The app reads and writes `rules/<key>.sieve` itself, off the GTK thread through one serial queue, atomically, and never over a file changed since it was read; the engine picks the file up by its modification time, so no command is added. Always / Never Junk list the sender and move the messages as Move to Junk / Not Junk do, and one Undo takes back both. `RulesFailed` is a banner entry per account (after the uncertain sends, before offline) with Open File, cleared when the file runs again, which the app also checks whenever the rules folder changes; `RulesApplied` is a toast. A folder renamed in Sealwax takes the rules that file into it along; a deleted one leaves them. Menu and Shift+F10 on a message row are a proposal for the user (ADR-017), as are the other open questions raised while building it.

### ADR-020 amendment — the user's decisions on folders and rules (2026-10-09)

**Status:** Accepted — user decisions, 2026-10-09, answering the questions raised while building them: (1) "Keep": Menu and Shift+F10 open a message row's menu ([ADR-017 amendment](#adr-017-amendment--menu-and-shiftf10-open-a-messages-menu-2026-10-09)); (2) "Folders with subfolders should start at the state the user left the app when the app is closed. New top-level folders go under the Inbox.": folds, and an open More folders, are remembered and follow a rename ([ADR-009 amendment](#adr-009-amendment--the-sidebar-comes-back-as-the-user-left-it-2026-10-09)), and new top folders go under the Inbox where every folder is under it, as built; (3) "Stay as is": Undo of Always or Never Junk also takes the sender off the list; (4) "Keep": the Rules dialog saves each change at once, and deleting a rule offers Undo instead of asking. More folders in name order wasn't answered and stays as built.

### ADR-020 amendment — a rule saved runs on the Inbox's mail (2026-10-09)

**Status:** Accepted — the user's request, 2026-10-09: "When creating a move to folder rule, all mails already in the inbox fitting that rule should immediately be moved to that specific folder, and only be visible there." It changes B1's "rules act on mail that arrives after an account is set up, and on a folder only through Apply Rules" for a rule just saved.

**Decision:** Save in the rule editor, for a new rule (Create Rule from Message's too) or one whose conditions or actions changed, switched on, runs **that rule alone** on every message the store holds in its account's **Inbox**, once the file holds it, as if each had just arrived there (Outlook's "Run this rule now on messages already in Inbox", Gmail's "Also apply filter to matching conversations"). `Command::ApplyRules` gains `rule` (the one rule's Sieve text, written by the rules model, run instead of the account's script; a text that doesn't compile answers `RulesError::Script` and isn't reported as the file's problem) and `undo_window`. Rules before it and their `stop` don't run; a rule switched on with its switch, renamed, moved or undeleted doesn't run (Apply Rules runs them all). Every run the user starts, this one and Apply Rules, queues its changes as **one batch whose ops wait for the undo window** (`Store::queue_rules` gains `not_before`; mail arriving keeps 0, due at once): the moved messages leave the Inbox at once through the overlay, and Undo puts them back without the server. `Event::RulesApplied` carries that batch, which becomes the last action (`triage::Controller::adopt`): Undo in the toast, `z` and Ctrl+Z (ADR-015). The run's toasts show in the account's Rules dialog while it is open, else in the window.

**Reason:** the user expects a new rule to sort what is already there; one rule alone does what its toast says, where the whole script could also move mail by rules the user never asked to run on old mail. The undo window: the engine's test undid a run whose moves had already reached the fake server, which sent no COPYUID, and the store couldn't say where the messages had gone (`Lost::Unknown`); waiting as the user's own moves do makes Undo always local.

**Not chosen:** a checkbox ("Also apply to the Inbox"), as Outlook and Gmail have it, since the user asked for it to happen at once; running the whole script; folders other than the Inbox.

### ADR-020 amendment — the rule-run choices kept (2026-10-19)

The owner kept the choices of 2026-10-09 on the sign-off sheet (2026-10-19): saving a rule runs that one rule on the Inbox's mail, with Undo; switching a rule on, renaming, reordering or bringing it back with Undo doesn't run it; changing what it matches or does runs it again.

## ADR-021 — A public repository, releases on GitHub and the AUR (2026-10-09)

**Status:** Accepted — user decisions, 2026-10-09 ("0.4.0 (Recommended)", "Fresh public repo (Recommended)", "AUR + GitHub Releases (Recommended)", "No in-app check (Recommended)"), on the user's "I am satisfied with where we are now, so I want the repo to be public, so bump the version one level. it needs instructions to install and uninstall, and it must be explained in a way that non tech persons can understand. Is there also a way to auto update the users installed version when I push an update? or a check for new update in the installed version".

**Decision:**
- **Version 0.4.0**, the state of 2026-10-09; 1.0.0 still follows M8's soak and the owner's sign-off (ML-096).
- **A fresh public repository.** GitHub kept serving the commits from before the 2026-10-09 rewrite by their hashes, the working docs with them (ADR-012 amendment). So the private repository is renamed `PixDevsApps/sealwax-archive` and stays private, and a new public `PixDevsApps/sealwax` gets only the rewritten history: `main` and the tags.
- **Releases** are tags `vX.Y.Z` with a GitHub release carrying the Arch package that `tools/package-source.py` and makepkg make (the owner's Microsoft client ID built in, ADR-008 amendment), a tarball of the same files for the AUR, and their SHA-256 sums. `CHANGELOG.md` holds each release's notes in plain words; `tools/release.py` makes a release from a tagged commit.
- **The AUR package `sealwax-bin`** (`packaging/aur/`) installs the release's prebuilt files; it provides and conflicts with `sealwax`, the package built from source. Omarchy's Update runs `yay -Sua`, so people who installed it from the AUR get each release with their system update; nothing reaches them from a plain push. A downloaded package installs with `pacman -U` on the file, which pacman accepts unsigned (`LocalFileSigLevel = Optional`); `pacman -U` on a URL wants a signature (`RemoteFileSigLevel` defaults to `SigLevel = Required`), so the guide never offers it.
- **No update check in Sealwax:** it still contacts nothing but the user's mail servers, the sign-in service and the autodetect lookups (the user guide's promise).
- **INSTALL.md is written for people who aren't technical:** Omarchy's menu first, one command second, every step said in plain words; the build from source follows for developers.

**Reason:** the AUR is how Omarchy installs software from outside Arch's repositories, from its own menu (Install → AUR), and how its Update keeps it current, so Sealwax updates without code of its own and without a network request from Sealwax. A prebuilt package installs in seconds without Rust.

**Alternatives:** making the private repository public as it is (one switch; the old working docs readable by hash until GitHub's support purges them); a source package on the AUR (a 4-minute Rust build on every machine, with Rust installed for it); releases on GitHub alone (no automatic updates); a pacman repository of Sealwax's own (signing keys and a `pacman.conf` edit for every user); an update check in Sealwax, opt-in or on by default (a request to GitHub from every user, against the privacy promise).

**Consequences:** each release is the owner's act: a tag, a makepkg build, the GitHub release and the AUR update (`tools/release.py` does them in turn; publishing needs the owner's word). The AUR package needs the owner's AUR account and SSH key. The client ID is in every release's binary, as it is for any app with sign-in.

### ADR-021 amendment — the AUR waits; the download command first (2026-10-09)

The same day, the AUR answered the owner's registration with "New account registration is temporarily closed" (HTTP 503, a pause against automated sign-ups, no queue). Until the owner has an account, `sealwax-bin` isn't published: INSTALL.md and the README lead with one command that downloads the latest release's package (`releases/latest/download/sealwax-x86_64.pkg.tar.zst`, the stable name `tools/release.py` uploads) to `/tmp` and installs it with `pacman -U`, which also updates; uninstalling is `pacman -R sealwax`. Nothing updates by itself until the AUR package exists; then `tools/release.py aur` publishes it, INSTALL.md puts the Omarchy menu first again, and someone who installed the download moves over by installing `sealwax-bin`, which replaces `sealwax`.

### ADR-021 amendment — no AUR package (2026-10-18)

**Status:** Accepted — user decision, 2026-10-18: "please remove the AUR package will follow, as I think AUR is closed for god, or at least Omarchy have stopped using it", then "Yes, please takeit out of the README and the plan too".

**Decision:** Sealwax gets no AUR package. Releases are the tag and the GitHub release with the package (`tools/release.py build` and `github`); people install and update with INSTALL.md's one command. The README and INSTALL.md no longer promise an AUR package or an Omarchy-menu install. `tools/release.py aur` and `packaging/aur/sealwax-bin/` stay in the repository, unused; a new decision brings them back or removes them.

**Reason:** the owner's judgement that the AUR won't be a route for Sealwax (its registration closed to new accounts on 2026-10-09). Not checked here beyond this machine: Omarchy's own scripts on it still update AUR packages (`/usr/share/omarchy/bin/omarchy-update-aur-pkgs` runs `yay -Sua` when the AUR is reachable, read 2026-10-18).

**Consequences:** nothing updates Sealwax by itself: an update is the install command run again (INSTALL.md, "Updates"). ADR-021's "Omarchy's menu first" for INSTALL.md no longer applies.

### ADR-021 amendment — Check for Updates, only when the user asks (2026-10-20)

**Status:** Accepted — the user's request, 2026-10-20: "I need a check for updates in Sealwax. It should be placed between the Rules and Quit in the dropdown menu. The app should not automatically check for updates, but only when the user click that button/link in the menu. It should not direct the user to github, but check the users version against the repo version. If there is no new vesion, just state something like \"You have the latest version\". If there is a new version available, add a copy-able code the user can paste into his/hers terminal to update. As it is now the users needs to periodically check github for updates themselves, which is not optimal".

**Decision:** a command, **Check for Updates…** (`check-for-updates`, General, the application's; no default key, ADR-017), in a section of the main menu of its own, after the settings section (which ends with Rules…) and above Quit (the registry keeps a category's commands together, so a General command can't follow Rules… within one section). Run, it opens a dialog ("Checking for updates…", Cancel) and the engine makes one HTTPS GET of `https://api.github.com/repos/PixDevsApps/sealwax/releases/latest` (GitHub's latest release: never a draft or a pre-release), with the User-Agent `Sealwax`, no cookie, no Referer, no proxy, the platform verifier, 20 s at most. Its `tag_name` is read as `vX.Y.Z` with plain numbers and nothing else, and compared with the running version (`sealwax_domain::updates`). The dialog then says "You have the latest version" (also for a build newer than the latest release), "Sealwax X.Y.Z is available" with INSTALL.md's install command for that release's package (`releases/download/vX.Y.Z/sealwax-x86_64.pkg.tar.zst`, built from the parsed numbers), selectable and with a **Copy Command** button, or why it couldn't check (offline, timed out, a certificate that didn't verify, GitHub limiting requests, no release, an unreadable answer). Sealwax never checks by itself, never opens GitHub in the browser, and never runs the command.

**Reason:** ADR-021's no-check rested on the AUR keeping Sealwax current; without an AUR package (the amendment of 2026-10-18) people had to watch GitHub themselves. A check the user starts keeps the promise that Sealwax contacts nothing on its own: the request carries nothing about the user, and GitHub learns only that some Sealwax asked.

**Alternatives:** a check at startup or on a timer, opt-in or not (ADR-021's reasons against still hold, and the user asked for none); opening the releases page (the user asked not to); `github.com/…/releases/latest`'s redirect instead of the API (no rate limit, but it reads an HTML route's Location header, which GitHub may change); installing the update from Sealwax (it would need root through polkit, and a package downloaded and run by the app itself).

**Consequences:** GitHub's API answers 60 requests an hour per address without an account; a network over that limit gets "Try again in an hour". The dialog's command assumes the package install of INSTALL.md (pacman); a build from source gets the same command, which replaces it with the release's package. The user guide's privacy table names GitHub, only on request; INSTALL.md's "Updates" points to the command.

### ADR-021 amendment — what 1.0.0 needs (2026-10-21)

**Status:** Accepted — the owner's answers on the sign-off sheet (D18 "When the P1 cards are done", D14 "Yes, use Docker for 1.0's install test", D16 "Keep the wax seal", D17 "A file in the package, made by our own script", 2026-10-21), then "Please start the work on whats signed off".

**Decision:**
- **1.0.0 goes out when the sign-off sheet's P1 cards are done.** P2 and P3 cards still open then go into the release notes' known limitations or the 1.x list. Each publishing step still waits for the owner's word.
- **The clean-container install test** (ML-095) runs for 1.0.0 and its release candidates: `tools/install-test.sh` installs the package in a fresh `archlinux:base` container and runs the installed binary headless, with seccomp and Docker's masked `/proc` paths lifted for that container only, so WebKit's sandbox is tested rather than switched off (the alternatives in the M9 hardening report). Later releases ask again.
- **The wax seal stays the icon;** the 16 and 24 px sizes smooth the rings and draw a bold @, as the seal's own turned to mush there (`tools/make-icons.py`).
- **The crates' licenses ship in the package** as `/usr/share/licenses/sealwax/THIRD-PARTY-LICENSES.txt`, made by `tools/licenses.py` from the packaged `Cargo.lock` (the binary's dependencies as `cargo tree -p sealwax` resolves them for x86_64 Linux, normal and build) and attached to each GitHub release. No new tool to install; About Sealwax doesn't list them.

### ADR-021 amendment — Update Now: signed releases installed through polkit (2026-12-18)

**Status:** Accepted — the owner's request, 2026-12-18: "Would it be possible to implement an easier way to update Sealwax?: I am thinking of when the user clicks check for updates, if there is an update there is an update now button, when clicked the update goes in the background, the sudo password field opens when/if needed, and when update is finished, Sealwax closes and opens again automaticly", then "yes to all" to building it (proposed as 1.10.0), the password through the desktop's own dialog (polkit) rather than a field in Sealwax, and signed release packages; released as 1.9.2 at the owner's "I want it to go out as version 1.9.2", the same day.

**Decision:** this reverses the 2026-10-20 amendment's "never runs the command".
- **Update Now** in Check for Updates' dialog, when a newer release is out, the running program is the package's `/usr/bin/sealwax`, and the package's helper and key, `pkexec` and `gpgv` are there (`sealwax_infrastructure::update_install::Installer::available`). The command stays, under an expander. Not in the Flatpak, which has no Check for Updates; not in a build from source, which keeps the command.
- **Download:** the engine fetches the release's `sealwax-x86_64.pkg.tar.zst.sig` and `sealwax-x86_64.pkg.tar.zst` (`releases/download/vX.Y.Z/`, the version's numbers as Check for Updates read them) with the same client as the check (User-Agent `Sealwax`, nothing about the user, the platform verifier, no proxy; HTTPS only, through at most five redirects, as GitHub sends release files from another host), into `$XDG_CACHE_HOME/sealwax/update/<request>/` (0700), at most 256 MiB and 16 KiB. It goes on with the dialog closed; Cancel Update stops it while it downloads.
- **Signature:** every release since 1.9.2 carries a detached OpenPGP signature of its package, made by `tools/release.py build` with the Flatpak repository's key (ADR-027; RSA 4096, user ID "Sealwax Flatpak repository", fingerprint `F4B547DC29F4B463333B0778C3A84406A8A78141`), whose public half is committed as `packaging/release-key.asc` and installed by the package as the binary keyring `/usr/share/sealwax/release-key.gpg`. `build` and `github` stop unless the signature verifies with that file. Sealwax checks the signature with `gpgv` before it asks for anything, so a bad download never asks for the password.
- **Install:** `pkexec --disable-internal-agent /usr/lib/sealwax/install-update PACKAGE SIGNATURE`. The polkit action `io.github.pixdevsapps.Sealwax.install-update` (`auth_admin` every time, active sessions only) names only that helper; the desktop's polkit agent asks for the password, and Sealwax never sees it. The helper, a short bash script, reads both files as the asking user (`setpriv` to `PKEXEC_UID`) into a 0700 folder of root's, checks the signature again with `gpgv` against the installed key, has `pacman -Qip` name the package `sealwax` and `vercmp` find it newer than the one pacman has installed, and runs `pacman -U --noconfirm` on its own copy; it answers with exit codes that Sealwax turns into what the dialog says.
- **Restart:** installed, Sealwax quits as Quit does and starts again with a window through the restore's restart (ADR-036: `exec` of the program, which is the new one), after 1.5 s; while a draft is being written or a backup or restore is under way it asks (Restart Now or Later), and Restart Now goes through Quit's questions about drafts.

**Reason:** the owner wants updating to take one click. polkit is how a desktop app gets root for one task without a terminal: the password goes to the desktop's own agent (Omarchy's shell has one), and the action can be limited to one program. The 2026-10-20 amendment turned this down because the app would install a package it downloaded itself; a signature by a key the installed package already holds, checked by root, answers that: someone who can change a GitHub release, or the connection, still can't get a package installed. Reusing the Flatpak key keeps one secret to guard instead of two, and its public half is already published with the Flatpak repository.

**Alternatives:** a password field in Sealwax piped to `sudo -S` (Sealwax would hold the root password; rejected by the owner's "yes to all"); a terminal opened with the command (depends on which terminal, and still a terminal); `pkexec pacman -U` directly (the prompt would allow any pacman command, and nothing would check the package); a checksum from the same release instead of a signature (catches a broken download, not a changed release); a key of its own for packages (one more secret to keep and back up, for no gain while both live in the same place); a pacman repository of Sealwax's own (ADR-021's reasons against still hold: a `pacman.conf` edit and a key import for every user); `auth_admin_keep` (a second process could use the kept authorization for five minutes).

**Consequences:** the package gains `/usr/lib/sealwax/install-update`, the polkit action in `/usr/share/polkit-1/actions/` and `/usr/share/sealwax/release-key.gpg`; `polkit` joins the optional dependencies and `gnupg` the build ones. Each release needs the release key in `.local/flatpak/gpg` (or `SEALWAX_FLATPAK_GPG_HOME`) for `build`, and uploads the signature. A lost or leaked key needs a new key in a release installed by hand, as the Flatpak repository already would. Versions before 1.9.2 have no Update Now: the first update it can do is from 1.9.2 to the release after. The user guide's privacy table names the download, only on Update Now. Not testable headless: the real polkit prompt, `pkexec` running the helper as root, and pacman installing; those are the owner's manual test.

## ADR-022 — The headless checks run GTK's Broadway daemon with a patch of Sealwax's (2026-10-19)

**Status:** Accepted — 2026-10-19 (the user: "Yes please, go ahead", to accepting it as a stopgap until a GTK release fixes the renderer); proposed the same day by the session asked to keep `tools/ci.sh --ui` working after the system upgrade of 2026-10-18. The patch goes once a GTK release fixes the Broadway renderer.

**Decision:** from GTK 4.24, `tools/headless.sh` runs `gtk4-broadwayd` built from GTK's own release tarball for the installed version with `tools/broadwayd/reuse.patch` (`tools/broadwayd/build.sh`: the tarball checked against `tools/broadwayd/SHA256SUMS`, the daemon built once per version into `target/`). The patch makes the daemon copy a node that a frame sends twice, and stand in an empty node for an id it no longer has, instead of aborting. Nothing in Sealwax's package or binary changes. The patch goes when a GTK release fixes the cause; a GTK version without a checksum line stops the headless runs until someone checks the patch against it.

**Reason:** GTK 4.24's icons can put one render node twice into a frame (GtkSvg's node cache), and the Broadway renderer, which keys reuse on the node's pointer, then sends a stream the daemon asserts on (TESTING.md, "GTK 4.24's Broadway daemon, patched for the headless checks"). Without the daemon the self-tests can't run, and no GTK release fixes it yet; no upstream report existed on 2026-10-19.

**Alternatives:** waiting for a GTK fix (`ci.sh --ui` unusable meanwhile; Broadway is deprecated, so a fix may be slow); `GSK_RENDERER=cairo` (Broadway's cairo path sends a malformed node and aborts on the second frame); an `LD_PRELOAD` that ignores the assertion (`g_assertion_message_expr` doesn't return); a proxy rewriting the app's node stream (it would have to rebuild nodes and pass textures' file descriptors); a GTK of our own for the app (a whole GTK build); changing how Sealwax draws its icons (any two identical symbolic icons trigger it, GTK's own included).

**Consequences:** the headless runs need a C compiler, `pkg-config`, `patch`, `curl` and Python, and download a 17 MB tarball from download.gnome.org once per GTK version and checkout. A browser on such a display could show a copied node or a blank where the stock daemon would have aborted; the self-tests' client draws nothing, and screenshots come from GTK in the app. Each GTK update needs a look at the patch and a checksum line.

### ADR-022 amendment — GTK 4.24.2 keeps the patch (2026-12-03)

GTK 4.24.2 (installed here 2026-11-26) still gets the patched daemon: its NEWS lists no Broadway change, `reuse.patch` still applies, and `tools/broadwayd/SHA256SUMS` gets its tarball's line, checked against download.gnome.org's `gtk-4.24.2.sha256sum` (not compared with Arch's gtk4 1:4.24.2-1 sources). Until the line was there, `tools/ci.sh --ui` stopped before its first self-test. Not checked: whether 4.24.2's stock daemon still aborts.

## ADR-023 — Group by sender and List-Unsubscribe (2026-10-29)

**Status:** Accepted — the user's decisions, 2026-10-29 ("let's do #24 alongside #14", then the recommended answer to each design question), for 1.1 ([ADR-013 amendment](#adr-013-amendment--group-by-sender-and-list-unsubscribe-into-11-2026-10-29)). Keys are proposed, not bound (ADR-017).

**Decision:**
- **Group by** (issue [#24](https://github.com/PixDevsApps/sealwax/issues/24)): a mode of the message list, None (as today), Sender or Domain, on any folder and on All Inboxes. Grouped, the list shows one row per sender address (lowercased) or per the address's domain: the latest name, the address or domain, how many messages and how many unread, the latest subject and date, newest first. Opening a row shows that sender's or domain's messages in the same folder as an ordinary list with the reader beside it; Back (and Escape) returns to the groups with the row selected. A search shows its results ungrouped. The mode is remembered with the window's layout.
- **List-Unsubscribe** (issue [#14](https://github.com/PixDevsApps/sealwax/issues/14)): Sealwax keeps a message's `List-Unsubscribe` and whether `List-Unsubscribe-Post: List-Unsubscribe=One-Click` (RFC 8058) is present; mail already synced gets them once, from a header-only FETCH per folder (or from stored originals for POP3). `is:subscription` finds mail that has the header. **Unsubscribe** acts on the selected messages, one sender at a time, always after a confirmation that names each sender and how it will be done, in this order of preference: (1) **one-click**: Sealwax sends the POST itself (HTTPS only, `List-Unsubscribe=One-Click` as the form body, no cookies or credentials, the generic User-Agent, no redirects followed, a time limit, and never to a loopback, private or link-local address); (2) **by email**: a `mailto:` method becomes a prepared message (its address, its `subject` or "unsubscribe", its `body`) sent through the outbox from the account the mail came to; (3) **a web page**: opened in the browser only from the dialog, one per click. Sealwax remembers what it unsubscribed from, and the dialog says so on that sender's later mail. The reader shows an Unsubscribe link in the card header of every message that has the header (the owner's word, 2026-10-29, after trying it: the button in the details was too hidden), and the command is in the reader's ⋮ menu.

**Reason:** the owner chose the Spark-like list over Spike's chat view (it reuses the list, the reader and their safety rules; a chat view would be a second reader for hostile HTML), a list mode over a sidebar entry (it works in every folder), unsubscribing in the app over sending everything to the browser (so a search for `is:subscription`, select all, Unsubscribe works, as #14 asks), and a backfill over new mail only (old newsletters are the ones people want to leave).

**Alternatives:** a Spike-style conversation view of a sender's mail; a "Senders" entry in the sidebar; opening every method in the browser or the composer (Sealwax never contacts a sender, but no bulk unsubscribe); new mail only.

**Consequences:** schema v13 (two columns on `messages`, a backfill marker per folder, a table of unsubscribes) and two more header fields in every header FETCH. Sealwax now makes an HTTPS request to an address a message names, which tells that sender the address is read; it happens only on the user's confirmed command, and the safeguards above hold. RFC 8058 asks receivers to check that a DKIM signature covers both headers; Sealwax doesn't verify DKIM, so the dialog names the host the POST goes to. SECURITY.md and the user guide describe both.

### ADR-023 amendment — a group takes the mail commands (2026-10-30)

**Status:** Accepted — the owner's answers of 2026-10-30 on issue [#25](https://github.com/PixDevsApps/sealwax/issues/25) (bulk actions on a group): the group row takes the commands; no confirmation, Undo is enough; Unsubscribe on a group, with its mail archived or deleted too, in the same change; its own release, 1.1.1.

**Decision:** with a group selected in Group by Sender or Domain, Archive, Delete, Move to Junk, Move to…, Star, Mark as Read and Mark as Unread act on all of that group's mail in what the list shows (the folder or All Inboxes, with the chip's filter), with their usual keys, menus and Undo, and the selection goes on to the next group. The mail is read from the store when the command runs, not from the list's rows, so a group larger than the list keeps loaded is taken whole. The reader shows the group's page: its name, how many messages and how many unread, and the commands as buttons, Unsubscribe… among them. **Unsubscribe…** on a group leaves the sender's list from its newest message with the header; the dialog then offers "Their N messages here": Keep, Archive or Delete (the ones that apply), done when Unsubscribe is chosen. With only a web page to unsubscribe on, Unsubscribe in the dialog does that choice only.

**Reason:** the request was to act on a group without handling each message; the commands people already know, on a new target, need no new key (ADR-017). A Select All in the list, the alternative, goes through the list's rows (at most 4,000 loaded, 10,000 search results) and takes two steps.

**Alternatives:** Select All in the message list; several groups selected at once; a confirmation above a size.

**Consequences:** a new store read (`group_mail`); no schema, engine or protocol change: the server sees the moves and flag changes a large selection makes.

## ADR-024 — Pinned senders (2026-10-31)

**Status:** Accepted — the owner's answers of 2026-10-31 on issue [#26](https://github.com/PixDevsApps/sealwax/issues/26): the name "Pinned"; a new pin lasts *until read* by default; its own release ([ADR-013 amendment](#adr-013-amendment--pinned-senders-its-own-release-2026-10-31)). The reporter's two cases, from the issue: a domain whose mail stays pinned (a club whose coaches write from one domain, read again often), and a sender whose mail is pinned until it is read (monthly bills). No key (ADR-017).

**Decision:**
- A **pin** names a sender address (as `sender:` takes it) or a registrable domain (as `domain:` takes it), and has a mode: **until read** (the default) or **always** (for as long as the mail is in the Inbox). Pins belong to no account and stay on this computer; they never reach the server.
- **Pin Sender**, **Pin Domain** and **Unpin Sender** act on the selected messages, or on a group of Group by Sender or Domain. They are in the message's right-click menu (Pin Sender and Pin Domain, or Unpin Sender when it is pinned), the reader's ⋮ menu and the command palette. Pinning shows a toast whose **Keep Pinned** makes the pin *always*; unpinning shows one with Undo. **Pinned Senders…** (main menu, palette) lists every pin with its mode and an Unpin button. Sealwax's Preferences is `config.toml`, so the list is a dialog of its own (the reply on #26 said "Preferences").
- Each Inbox and All Inboxes list a **Pinned** section first: the newest 10 messages of the view whose sender or domain is pinned, unread for an *until read* pin, any for an *always* pin; the chips filter it. Those rows aren't repeated in the dates; a pinned sender's older mail stays in its date. Every row from a pinned sender, in any folder or search, shows a pin beside the name.
- **Store:** schema v14, a table `pinned_senders` and two partial indexes, a sender's and a domain's mail per folder newest first with the filters' columns, so the section is read from the indexes alone, ten rows per pin and folder at most. The view's count, paging and change events stay those of the whole view: the section's rows come first, and a page of the dates walks the plain index from the matching place and skips the section's rows in Rust. A change to a pinned sender's message, or to the pins, reloads the open views; any other change is a splice as before.

**Reason:** the reporter asked for both modes, and for domains; a section at the top of the list is where "don't miss it" mail belongs, and the cap keeps the dates on the first screen (14 rows show at 1440 px). Measured on the 100,000-message fixture Inbox (TESTING.md, 2026-10-31), the list is as fast with pins as without: the speed risk the reply on #26 named was a query that read the whole index, found by that measurement and fixed before this was accepted.

**Alternatives:** a Pinned view in the sidebar (cheap, but a place to go and look, not the top of the list); starred mail first (moves every starred message, not the senders chosen); leaving pinned rows in their dates as well (no paging change, but every pinned message twice); a key (none until the owner picks one).

**Consequences:** schema v14; the indexes take about 16 MB at 100,000 messages (the fixture store's file went from 215.6 to 231.9 MB through the migration and the benchmark), built once by the migration. The sections gain a sixth, Pinned, before Today. A reload instead of a splice when a pinned sender's message changes (marking it read moves it to its date); the reader's "n of N" follows the list after a reload.

### ADR-024 amendment — pinned groups first in Group by (2026-10-31)

**Status:** Accepted — the owner's word, 2026-10-31 ("build the pinned-groups-first change, test that it's working as it should according to the users request, bump to 1.1.3"), after the reporter's reply on #26: with the club's domain pinned *always* and its mail all read, they expected its group at the top of Group by, and 1.1.2 left it where its newest message put it. The first design sketch had pinned groups first; 1.1.2 left it out.

**Decision:** in Group by Sender and Group by Domain, in an Inbox and in All Inboxes, the pinned groups come first, newest first, then the rest as before: a group whose pin is *always*, and one whose pin is *until read* while it has unread mail (the Pinned section's rule, applied to the group). In Group by Sender a sender is pinned by its address or by its domain; in Group by Domain only a domain's pin names the group, so a pinned sender doesn't move its domain. Every pinned group shows a pin, in any folder; outside the Inboxes the groups keep their dates. The store sorts them (`senders::groups`, one subquery on `pinned_senders` per group), so the 5,000-group cap never drops a pinned one. Store test `pinned_groups_come_first_in_the_inboxes`; self-test `list-pinned` takes the reporter's case.

### ADR-024 amendment — a pinned sender lifts its domain's group (2026-11-01)

**Status:** Accepted — the owner's word, 2026-11-01 ("dig into #26 so it works as intended"), after the reporter's report on 1.1.3: pinned domains come first in Group by Domain and move when their pin changes in Pinned Senders, but pinned senders "don't float to the top" and don't move when changed there; and Pinned Senders sometimes shows nothing until it is opened again. The store and the app put a sender pinned *always* first in Group by Sender (a headless repro and a randomized store check against a model agree); in Group by Domain, the amendment above let only a domain's pin move its group, which is what they saw while changing both kinds of pin under the dialog.

**Decision:** in Group by Domain, a pinned sender also pins its domain's group: the group shows a pin when a pinned sender has mail in it, and comes first in the Inboxes while that pin leads (*always*, or *until read* while that sender has unread mail there), with the group's own domain pin as before. Unpin on such a group takes off the domain's pin and the pins of the senders writing from it, with Undo. The pins the app keeps for the commands and the dialog are read once the store is open (the window can be built before it opens, which left them empty until the next pin command), again when Pinned Senders opens, and an older read answering after a newer one is dropped (the store has two readers). A pin's toast replaces the previous one, as the rules' do. Store tests `pinned_groups_come_first_in_the_inboxes` (updated) and `pinned_groups_match_a_model` (new: 60 random mailboxes and pins, both groupings, an Inbox and All Inboxes); self-test `list-pinned` takes the reporter's new case (a read sender's pin switched to Always in the dialog moves its group in both groupings, under the dialog).

## ADR-025 — Workspace hygiene: a lint policy, the MSRV and dependency checks in CI, the spikes archived (2026-11-04)

**Status:** Accepted — the owner's word, 2026-11-04 ("Start Phase 0 and 1, I go with your recommendations"), after an architecture review of 1.1.7's tree.

**Decision:**
- **Lints:** `[workspace.lints]` in `Cargo.toml`, taken by every product crate and devtool with `[lints] workspace = true`: `unsafe_op_in_unsafe_fn` and Clippy's `undocumented_unsafe_blocks`, `dbg_macro`, `todo` and `unimplemented` are errors; `allow_attributes_without_reason` warns, so every `#[allow]` says why. `clippy::unwrap_used` is set in each product crate's root (domain, infrastructure, engine, the app's library and binary), so it covers the shipped code and not test helpers; `clippy.toml` lets tests unwrap. `sealwax-domain` and `sealwax-engine` forbid `unsafe` outright. `tools/ci.sh` runs Clippy with `-D warnings`, so any of these fails CI.
- **CI checks** (`tools/ci.sh`): the MSRV (Cargo.toml's `rust-version`, 1.92) checks every target in `target/msrv`; rustdoc builds with `-D warnings`; `cargo deny --offline check bans licenses sources` (`deny.toml`: the licences the graph holds today, crates.io only, no wildcard versions; duplicate versions reported, not refused). Advisories stay with `tools/advisories.py`, so CI makes no network request.
- **Dependencies:** every version is declared once, in `[workspace.dependencies]`; the crates take them with `workspace = true`. `default-members` lists the four product crates, so a plain `cargo test` runs all of them; `cargo run` still runs the app.
- **The M0 spikes** move to `archive/spikes/`, a workspace of its own with its own `Cargo.lock` and the same vendored patches, excluded from Sealwax's. The files live code borrowed from them now live with that code (`app/examples/reader_support/{corpus,png}.rs`, `app/examples/composer_support/probe.rs`, `devtools/autodetect-measure/src/truth.rs`, S7's MIME fixtures in `tests/outgoing/`); the spikes reach them by path. S1's testbed suite leaves `tools/ci.sh --testbed` (it tests the spike's code, not Sealwax's) and runs by hand from the archive.

**Reason:** the spikes were workspace members, and Cargo merges the features every selected package asks for: under `--workspace`, S5 turned on reqwest's `rustls` feature, so CI built rustls with `aws-lc-rs` (and needed cmake and a C compiler) while the package, built with `-p sealwax`, didn't: CI compiled a different dependency graph from the one shipped (the runtime provider was pinned to ring either way). They also added 7 duplicate crate versions and 44k lines to every workspace build. Without a lint policy nothing kept the good state (no `unwrap` and a `SAFETY:` comment on every `unsafe` in shipped code) from slipping; the first MSRV check found three test and devtool call sites that only a newer compiler accepted, and rustdoc had 11 broken links.

**Alternatives:** deleting the spikes and tagging their last commit (loses buildable history the spike reports cite); `clippy::pedantic` as a whole (measured: `must_use_candidate` alone 833 warnings, `missing_docs` 2,047, noise for an unpublished app); `clippy::unwrap_used` workspace-wide (667 warnings, all in test helpers); `cargo deny check advisories` in CI (fetches the RustSec database).

**Consequences:** `tools/ci.sh` needs the MSRV toolchain installed (`rustup toolchain install 1.92`) and cargo-deny; it says so when either is missing. `Cargo.lock` loses the spikes' crates (551 lines). The archive is not built by CI and may rot; `cargo check --manifest-path archive/spikes/Cargo.toml --workspace --all-targets` passed on 2026-11-04.

### ADR-025 amendment — test code out of the released binary; the app's modules its own (2026-11-04)

**Status:** Accepted — the owner's decision 1 of the architecture review, taken as recommended on 2026-11-04 (a `uitest` crate with a `sealwax-selftest` binary), built at their word "Please start Phase 2".

**Decision:**
- **`test-hooks`**, a feature of the `sealwax` crate that only the new `uitest` crate turns on, builds in the self-test runner (`app/src/selftest/`, which stays in the app crate: it drives the widgets' internals, and moving it out would make most of the app public again), the sample mail (`reader::samples`), the in-memory composer backend (`composer::stand_in`, moved out of `backend.rs`), the `--self-test` option, the test records' `record()` and the accessors the self-tests and harnesses read (about 250 items behind `#[cfg(feature = "test-hooks")]`, `any(test, …)` where unit tests read them too). Without it, `test_hooks::recording()` is `false` at compile time and no record is ever kept. The released `sealwax` has none of it: `tools/ci.sh` (a `cargo build -p sealwax` of its own, as Cargo merges uitest's feature into a `--workspace` build), `tools/release.py build` (the packaged binary) and `tools/install-test.sh` check the binary holds no `--self-test`, no `SEALWAX_SELFTEST_ALLOW_LIVE` and no sample account address.
- **`uitest/`** (`sealwax-uitest`, not a default member, never packaged): the `sealwax-selftest` binary, whose `main` is the app's own `sealwax_app::main()`, so a script's second instance (`current_exe()`) is a whole Sealwax too; and the harnesses that were `app/examples/` (hostile, reader_*, composer_live, notify_live, palette, theme_*, remote_senders). Every `.sealwax-test` script, `ci.sh`, `kill9-compose.sh` and `notify_e2e.py` run `sealwax-selftest`. The install test starts the installed `/usr/bin/sealwax` to its first frame and runs the smoke script with a `sealwax-selftest` built from the same sources, mounted into the container.
- **The app's modules are the crate's own:** `lib.rs` exports only `main`; the 14 modules the harnesses drive are public only with `test-hooks` (`harness_mod!`), the rest are private, and `pub` items outside what the harnesses use became `pub(crate)` (an `unreachable_pub` sweep, kept on as a warning in the `test-hooks` build). `cargo clippy -p sealwax` (no feature) now reports dead code across the app; it found 20 functions no one called (deleted) besides the test-only ones (gated). rustc doesn't report an unused `pub` method of a `pub` type that is used, so the methods the harnesses keep `pub` were checked once more by making them crate-private in a scratch build (no new dead item).
- **The WebViews' hardening is written once** (`app/src/webview.rs`): the settings, the ephemeral context and session, and compiling the content filters, for the reader and the composer alike. The two copies had drifted (the composer lacked two of the reader's settings, both WebKit's defaults; the reader made the filters' folder on the GTK thread). A test reads the settings back from WebKit.
- **The store's suites** (19 files, 13.6k lines with the new `main.rs`) moved from `infrastructure/src/store/` to one test binary, `infrastructure/tests/store/`, over the public API and `store::testing` (the schema's steps, three codes and rules, behind a `test-support` feature the crate's own dev-dependency turns on, so `cargo test` needs no flag). Two tests of the store's own threads and schema check stay unit tests. `loopback` (the `/proc` socket owner lookup) is `test-support` only.
- **Not done:** the engine's tests into two binaries wait for phase 5.

**Reason:** 16.8k lines of self-test, its sample senders and test accessors shipped in the release binary, every app module was `pub` so rustc couldn't report dead code, and the reader's and composer's WebView hardening had started to differ.

**Alternatives:** a cargo feature without a second crate (the CI and install-test binary would then be `sealwax` built differently from the package under the same name); moving the self-test's source into `uitest/` (needs most of the app public); keeping the self-test in the release binary with an ADR saying why.

**Consequences:** a self-test needs `cargo build -p sealwax-uitest` (or a workspace build) first; `cargo build` alone builds only the app. A `--workspace` build's `target/debug/sealwax` carries `test-hooks`, so `ci.sh` builds the app alone again before its smoke run. New test-only accessors go behind `test-hooks`, or `cargo clippy -p sealwax` fails on them as dead code.

## ADR-026 — Domain value types: one rule in one place (2026-11-04)

**Status:** Accepted — the owner's word, 2026-11-04 ("Start phase 3"), the architecture review's phase 3; built on its own branch.

**Decision:**
- **Addresses** (`domain::address`): `EmailAddress` (an address Sealwax can send to, checked once: an ASCII local part, ADR-007, and a host name; its wire form with the domain in ASCII), `AddressKey` (two addresses are the same mailbox: case-insensitive, the domain in ASCII), and `looks_like_address` (what `accounts.toml` accepts). The composer, the MIME builder, `mailto:`, reply-all, identities, the setup assistant, the outbox and the account checks all ask these; the hand-written `eq_ignore_ascii_case` comparisons of addresses are gone (except the rules', which compare as their Sieve scripts match, with `i;ascii-casemap`), so a `Kari@Blåbær.example` and a `kari@xn--blbr-roah.example` are one person wherever Sealwax compares them. The store's saved keys (pins, groups, `sender:`, remote-content senders) keep their own fold, as saved (a change there is a schema change, decision 6 of the review). The two validation levels stay as they were: making `accounts.toml` refuse an account whose address can't be sent from would change which accounts load, which is the owner's call.
- **Account keys** (`domain::account::AccountKey`): the field is private. `AccountKey::parse` checks the rule (1 to 40 of `a`–`z`, `0`–`9`, `-`, `_`), `AccountKey::generate` makes a new one from random bits (the I/O stays in infrastructure), and `AccountKey::unassigned` names a new account's key until adding gives it one. Every reader goes through `parse`: `accounts.toml`, `layout.toml`, the pending-operations journal, and the store's rows (a row whose key doesn't parse is an error, as an unknown outbox state is since D3).
- **One place per rule:** percent-decoding (`domain::percent`, was five copies); Microsoft's and Google's hosts (`autoconfig::presets`, was three checks); the folders left out of the list and the folder roles (`domain::folders::{hidden, roles}`, was in the engine, which re-exports them); the state a failure leaves an account in (`domain::sync::SyncStatus`, was the engine's API, which re-exports it).
- **Whom a reply answers** (`compose::reply::{everyone, reply_target}`): the quick reply's target and Reply All's people, from the reader's widget file into the compose rules.
- **Names that meant two things:** the keyboard's `keymap::Layout` is `KeyboardLayout` (the window's stays `layout::Layout`); the palette's matcher module is `ui_model::fuzzy` (`theme::Palette` is the colours); a message's signing is `reading::SignatureKind` and the composer's signature `compose::identity::SignatureBlock`.
- **Typed errors:** `accounts_file::AccountFault` (was a `String`), `EditError` with `Display` and `Error`, `autoconfig::clientconfig::ClientConfigError` (was a `String`), `address::AddressError`, `account::InvalidKey`. Their messages are the old strings.

**Reason:** the review found two validation rules and four equality rules for addresses, `AccountKey(pub String)` built in 92 places and validated by its callers, pure rules in the engine and five copies of one decoder.

**Consequences:** a test that needs an invalid key can't build one any more; it checks that `parse` refuses it. New address comparisons use `address::same` or `AddressKey`; a new account key comes from `parse`, `generate` or `unassigned`.

## ADR-027 — A Flatpak from Sealwax's own repository (2026-11-11)

**Status:** Accepted — the owner, 2026-11-06 (the Flatpak's decisions D1–D8) and 2026-11-11: "Own Flatpak repo", hosted on "New repo + GitHub Pages", signed with a "New dedicated key", first in 1.3.0. (ADR-026 is taken by the domain types on their own branch.)

**Decision:**
- Sealwax is also built as a Flatpak (`io.github.pixdevsapps.Sealwax`, GNOME runtime 51, x86_64) for Linux distributions other than Omarchy and Arch. The Arch package stays the way to install it on Omarchy and Arch. One source tree: `packaging/flatpak/` holds the release manifest and a `.Devel` one, and `packaging/io.github.pixdevsapps.Sealwax.metainfo.xml` (AppStream) is installed by both packages.
- It is published in **Sealwax's own Flatpak repository**, not on Flathub: an OSTree repository served by GitHub Pages from `PixDevsApps/sealwax-flatpak` (https://pixdevsapps.github.io/sealwax-flatpak/), with `sealwax.flatpakrepo`, the app's `.flatpakref` and the GNOME runtime from Flathub (`RuntimeRepo`). People install it with `flatpak install --user https://pixdevsapps.github.io/sealwax-flatpak/io.github.pixdevsapps.Sealwax.flatpakref` and update with `flatpak update` or their software centre.
- The repository is signed with a key of its own ("Sealwax Flatpak repository", RSA 4096, no address), kept in `.local/flatpak/gpg` on the machine that makes releases and backed up by the owner; it is never committed. Only the last three commits are kept; static deltas make updates small.
- `tools/flatpak.py` builds the Flatpak from `git archive` of the tagged commit, checks it, and signs it into the site; publishing the site is a release step (BUILD.md "Making a release"), on the owner's word like the GitHub release. The Microsoft client ID is added to a copy of the manifest at build time, as the PKGBUILD's is (ADR-008 amendment, 2026-10-09), never committed, so D5's "client ID in a public manifest" no longer arises.
- What differs in the sandbox is in INTEGRATIONS.md "Flatpak": Omarchy's folders read only through `HOST_XDG_CONFIG_HOME`, Hyprland's corners from its Lua files, the Background portal, no Check for Updates, WebKit's sub-sandbox checked before any mail is shown.

**Reason:** Flathub's requirements (read 2026-11-11, "Generative AI policy") say that "Flathub manifests must not contain AI-generated or AI-assisted content", that "AI tools or agents must not open or automate Flathub submission pull requests", and that reviewers may reject a submission "based on the extent or role of generated material". Sealwax's code, docs and packaging are largely written with an AI assistant, so a Flathub submission would have to be written and run by the owner alone and could still be refused. An own repository ships now, gives users updates through Flatpak itself, and keeps every step in the project's hands.

**Alternatives:** Flathub (the store most people look in; see the reason); a `.flatpak` bundle on each GitHub release (simplest, but no updates); a `gh-pages` branch of the main repository (every clone would download the Flatpak's history); the owner's own GPG key (would publish their name and address in the repository's key).

**Consequences:** each release has a Flatpak step and one push to `sealwax-flatpak`. Users of the Flatpak trust this repository's key; a lost key means everyone adds the repository again, a leaked one means a new key and a note to every user. Sealwax isn't in GNOME Software's or KDE Discover's catalogue unless the repository is added. The Flatpak and the Arch package keep separate settings, mail and keyrings (`~/.var/app/io.github.pixdevsapps.Sealwax/`), and share the app-id, so only one should be installed. Flathub stays open for later, written and submitted by the owner, with the disclosure its policy asks for.

### ADR-027 amendment — the install command fetches the .flatpakref from the latest release (2026-11-12)

**Status:** Accepted — the owner's word, 2026-11-12, for 1.3.1.

**Decision:** the Flatpak's install command is `flatpak install --user https://github.com/PixDevsApps/sealwax/releases/latest/download/io.github.pixdevsapps.Sealwax.flatpakref`: the same `.flatpakref` as the repository's own, attached to every GitHub release by `tools/release.py github`, which stops if `tools/flatpak.py site` hasn't written it. The file still points at the repository on GitHub Pages, so the Flatpak itself, its signature and its updates come from there as before. The copy on GitHub Pages stays, so the command 1.3.0 gave keeps working, and the repository's page shows the new command.

**Reason:** GitHub counts how many times a release's file is downloaded and GitHub Pages counts nothing, so this is the only way to see how many people install the Flatpak without adding anything to Sealwax or to the repository. It is GitHub's own count of downloads: it says nothing about who, and Sealwax still sends nothing ([ADR-021 amendment, 2026-10-20](#adr-021-amendment--check-for-updates-only-when-the-user-asks-2026-10-20)). Flatpak follows the two redirects GitHub answers such a link with (checked with Flatpak 1.18.4 on 2026-11-12).

**Consequences:** the count is of first installs through that command: updates, installs through a software centre or `sealwax.flatpakrepo`, and installs with 1.3.0's command aren't in it. Every release must carry the file, or the command fails until one does; a release made by hand has to attach it. If the repository's address or key ever changes, the file on the latest release must be the new one.

## ADR-028 — Help without GitHub: the online guide, a support address and About in the app (2026-11-13)

**Status:** Accepted — the owner, 2026-11-13: "I go with your recommendations, but the Check for Updates should be as is, easily available and not hidden in a sub menu. Let's make this version 1.3.2", after the proposal of the same day.

**Decision:**
- People who install Sealwax from pixdevs.com, a post on X or Reddit, or the Flatpak may have no GitHub account, so Sealwax names a way to get help that needs none: the support address **support@pixdevs.com** and the online user guide **https://pixdevs.com/guides/sealwax/** (`domain::support`).
- The main menu has a **Help** section above Check for Updates, as plain items (no submenu): **User Guide** (opens the online guide), **Contact Support…** and **About Sealwax**. Check for Updates stays as it was, in its own section above Quit. The three are registry commands (`user-guide`, `contact-support`, `about`) in the palette, with **no default key**: F1 is the palette's (ADR-017), and `keys.toml` can bind one.
- **Contact Support…** shows the address and a few lines about this Sealwax (its version; Flatpak, package, development build or built from source; the system's os-release name and the architecture; `XDG_CURRENT_DESKTOP` and `XDG_SESSION_TYPE`; the GTK, libadwaita and WebKitGTK versions at run time; the number of accounts), each with a Copy button. The lines never carry an address, server, folder name, path or anything from the mail, and values from the system lose control characters and are cut at 80 characters. With an account, **Write to Support** opens Sealwax's own composer to support with the subject "Sealwax support" and the lines under room to write; the user sends it, or not. Without one, the dialog says to copy both into webmail; it doesn't hand a `mailto:` link to the desktop, which can lead back to Sealwax when it is the default mail app.
- The setup assistant's problems, and the note after a minute's wait for Microsoft's sign-in, have a **Get help from Sealwax's support** button that opens Contact Support: those who need help most often can't add an account yet.
- **About Sealwax** is libadwaita's About dialog: the version, the guide as the website, support (its link opens Contact Support), GitHub's issues, the MIT licence and the same lines under Troubleshooting.
- Outside the app: the AppStream metainfo's `homepage` and `help` are the online guide, and its description names the support address (AppStream accepts only web addresses as links, so there is no `contact` link); the `.flatpakref` gets `Homepage=` the guide. GitHub's issues and the security policy stay; SECURITY.md gives the support address as a first contact for those without a GitHub account.

**Reason:** the issue tracker reaches only GitHub users, and the Flatpak's users, many of whom arrive from other links, see Sealwax's GitHub address nowhere in the app. A support address shown where people get stuck, with the details a first reply would ask for, saves a round trip, and Sealwax being a mail app means the message can start in it.

**Alternatives:** a Help submenu (rejected by the owner: Check for Updates must stay in plain sight; the help items are plain items too); F1 for User Guide (GNOME's convention, but F1 is the palette's); a `mailto:` link for everyone (loops back to Sealwax when it is the default mail app, and does nothing useful without an account); the local copy of the guide in `/usr/share/doc` (the Flatpak doesn't ship it, and a Markdown file opens in an editor, not as a page); sending the details automatically (Sealwax sends nothing by itself, ADR-021 amendment of 2026-10-20).

**Consequences:** the support address and the guide's address are in every release; changing either needs a release (and the metainfo). The owner answers the mail sent there. A message to support goes from the user's own account like any other, and its details are the ones the dialog shows. The audit of accessible names leaves libadwaita's About dialog's lists out (their rows are named), as it does other libadwaita internals.

### ADR-028 amendment — a Help submenu, with Report an Issue (2026-11-13)

**Status:** Accepted — the owner, the same day, after trying 1.3.2 in a window before its release: "I would like those as a submenu under Help (only Check for updates stays as is) in that submenu I would like you to move Report issue/request feature there", then "I meant report an issue".

**Decision:** User Guide, Contact Support… and About Sealwax go into a **Help** submenu, in a menu section of its own where the plain items were; Check for Updates stays a plain item in its own section above Quit. About's "Report an Issue" link moves out of About into the submenu as a registry command, **Report an Issue** (`report-issue`, no default key), which opens a new issue on GitHub (`domain::support::NEW_ISSUE_URL`); About keeps the guide, support and Troubleshooting. The registry says which section is a submenu (`MenuSection::submenu`), so the menu stays generated from it (ADR-017). This replaces "as plain items (no submenu)" above, and the "Help submenu" alternative is now the choice; Check for Updates' place, the reason that alternative was rejected, is kept. The submenu opens beside the main menu on hover (GTK's nested popover menu, `PopoverMenuFlags::NESTED`), not by sliding into the menu's place on a click, at the owner's word after a second look the same day: "I want the sub menu to open on hoover, not on mouse click as it is now".


### ADR-028 amendment — the homepage is the product page (2026-11-15)

**Status:** Accepted — the owner, 2026-11-15: "release it as 1.4.2 together with reach-plan phase 3" (phase 3 of the plan for the repository's reach, 2026-11-14).

**Decision:** the AppStream metainfo's `homepage` and the `.flatpakref`'s `Homepage=` become Sealwax's product page, **https://pixdevs.com/omarchy/sealwax/**, the same address as the GitHub repository's website. The online guide stays the metainfo's `help` link and what **Help → User Guide** opens. The metainfo and the `.desktop` file gain search keywords (outlook, microsoft 365, gmail, offline, keyboard, privacy, sieve, omarchy, and `pop3` in the `.desktop` file), so software centres and app launchers find Sealwax by them.

**Consequences:** a software centre's "Website" button shows the product page, with its screenshots and install choices, instead of the guide; nothing in the app changes.

## ADR-029 — 1.5.0: the unread count as a file, saved searches with the layout, HTML signatures from files (2026-11-16)

**Status:** Accepted — the owner, 2026-11-16, leaving the open choices of the 1.2 design to the recommendations ("For the 1.2 theme: You choose the best options").

**Decision:**
- **Go to Folder…** (`go-to-folder`) is `g` then `f`: a sequence, so ADR-017's one-key rule is kept, and `f` was free after `g`. It is Move to…'s picker over every account's folders, All Inboxes first, a folder's account named beside it when there is more than one.
- **Forward as Attachment** (`forward-as-attachment`) has no default key. It attaches each selected message whole as `message/rfc822`, `7bit` as it is when the message is 7-bit with CRLF line ends and lines of at most 998 bytes (RFC 2046 forbids base64 there), else as `application/octet-stream` in base64 under the same `.eml` name; Sealwax never sends 8-bit data, since it doesn't ask for 8BITMIME. Only the server's original is attached, never the copy a store keeps as its text parts.
- **Saved searches** are kept in `layout.toml` (`[[search]]`: name, query, view), not in the store: a new table would raise the store's schema, which an older Sealwax then refuses to open, and these few lines of the user's own state need no SQL. They are a **Searches** section of the full sidebar under All Inboxes (no counts: a count would run every search on every change), at most 50, and follow a renamed folder. A search of every folder runs from All Inboxes. **Save Search…** has no default key; Rename and Remove are a saved search's menu, like Empty Trash outside the palette.
- **The unread count** for other programs is a file, `$XDG_RUNTIME_DIR/sealwax/unread.json` (`{"version":1,"pid":…,"unread":…,"accounts":[{"name":…,"unread":…}]}`), written atomically when the counts change and removed at quit, with `sealwax --unread` to print it. `unread` is All Inboxes' number. Accounts are named by their label, or "Account N", never by their address. In a Flatpak the file is in `$XDG_RUNTIME_DIR/app/<app-id>/`, the folder the host sees.
- **The Omarchy bar widget** is a plugin in `contrib/omarchy-plugin/` (`io.github.pixdevsapps.sealwax-unread`): the icon, the number beside it only when it isn't 0, a click that runs `uwsm-app -- sealwax`. Sealwax never installs it (the app doesn't write `~/.config`); publishing it to Omarchy's marketplace is the owner's.
- **HTML signatures** come from files: `signature_html` on an account or identity names an `.html` file under `~/.config/sealwax/signatures/`, its images in its folder. They go through the composer's allowlist, local images become inline `cid:` parts, and anything else is left out ([SECURITY.md](SECURITY.md)). The composer inserts the signature when a message starts and when the sender changes; a draft keeps what was inserted. When the file can't be used, the plain `signature` is used and a toast says why. **Signature…** (`edit-signature`, no key; the account heading's menu and the palette; added the same day at the owner's word after trying a hand-written file: "make this easier for the user … a template where the user can upload image and fill in his/hers information") is a form, not an editor: name, title, company, phone, website and a logo, with a preview. It writes `<key>/<address>.html`, the fields as `<address>.json` beside it (so it opens with them again) and the logo as `<address>-logo.<ext>`, then sets `signature_html` in place in `accounts.toml` (`accounts_file::set_signature_html`, read back before it is written). A hand-written file is never overwritten; Remove Signature takes the line out and leaves the files. After the owner's look at its first, plain layout ("I would like it to look more like screenshot 2, with option to add social media links as well (But everything in Sealwax's style)"), the form makes a **designed** signature, and after a second look ("simpler, as Sealwax is, just the icons without background and suitable for both light and dark mode. The Name in one color only and real social media icons"): picture (a photo cropped square with GdkPixbuf and shown round, or a logo), the name in bold, title and company in grey, the social profiles as their brands' icons (Simple Icons 9.21.0, CC0, `infrastructure/assets/signature/SOURCES.md`), a thin line, and address, phone, email and website after small icons. It sets no text colour but one grey (`#8a8a8a`, readable on white and near-black, used for the title, company, line and every icon) and no background, so the reader's own light or dark colours apply; tables and inline styles. Its styles reach the recipient only while the file is exactly what `template_html` makes of the `.json` fields (`signatures::load` regenerates and compares); then the styled HTML, Sealwax's own with every field escaped and only `http(s)`/`mailto:` links, is kept as the draft's hidden part (`identity::STYLED_SIGNATURE_TYPE`), shown not editable in the composer (`setStyledSignature`), and put in place of the signature's cleaned `div` by the MIME builder; the part itself is never sent, and one read from a message is a file like any other. A hand-edited file is sent as plain formatting.

**Reason:** each choice is the 1.2 design's recommendation, or the smallest one that keeps the rules: no schema change for a list of names, no D-Bus property that would start Sealwax just to read a number, nothing remote in a signature, and the user's own files only.

**Alternatives:** a D-Bus property for the count (cleaner for D-Bus clients, but a QML widget needs a binding, and with Sealwax not running the bus would start it); saved searches in the store (schema v15) or only in the search suggestions; a signature editor in the app (the form covers the common case; a file covers the rest), or keeping the file's styles (the composer can't write them, so what was sent would differ from what it shows); 8-bit forwarded messages.

**Consequences:** the file's format is a promise to the widgets that read it: a change gets a new `version`. A downgrade to 1.4.x keeps working, `layout.toml`'s `[[search]]` tables left alone. An HTML signature's colours and fonts are lost; the guide says what is kept. The quick reply keeps the plain signature.

### ADR-029 amendment — the count takes in the Inboxes' folders and the user's own; the widget lists them (2026-11-21)

**Status:** Accepted — the owner, 2026-11-21, with a screenshot of their sidebar (1 unread in the Inbox, 1 each in three folders under it, the bar showing 1): "It does not pick up the unread emails in the sub folders, only the ones in inbox … when the user clicks the icon in the bar, it shows which account/folder has unread mail, and with a click the user are taken to that account folder", then "Also be sure it picks up unread for every possible instance, eg. pinned".

**Decision:**
- **What counts:** each account's Inbox, every folder under it, and the user's own folders (the sidebar's "More" and the folders under them); not Sent, Drafts, Archive, Junk or Trash, nor the folders under them, nor a `\All` folder. A pinned sender's mail is in the Inbox and counts there. The sidebar's All Inboxes keeps the Inboxes' own number.
- **The file** keeps `version` 1 and gains fields: each account has `folders`, its counted folders with unread mail in the sidebar's order (`key`, the sidebar key `folder-N`; `name`, as the sidebar shows it; `parent`, the names it is under, apart by `/`; `unread`), and the account's and the total `unread` are their sums. Folder names go in the file, as the account's label already did (the file is the user's, 0600 in a 0700 folder); an address never does.
- **`sealwax --folder KEY`** (`folder-N` or `all-inboxes`, nothing else accepted) is forwarded to a running Sealwax like a `mailto:` link: the window shows that folder, a new window opening on it; a key Sealwax doesn't have shows the window as it was.
- **The widget** (1.1.0): a left click opens a list (`PopupCard`) of the folders with unread mail and their numbers, under each account's name when the file has more than one account, and **Open Sealwax**; a folder's line runs the `command` with `--folder KEY`, after checking the key against `^(folder-[0-9]{1,19}|all-inboxes)$`, since the bar runs it through `bash -lc`. A right click, or any click while Sealwax isn't running, opens Sealwax. A file from Sealwax 1.5.0–1.6.2, without `folders`, shows one line per account that opens Sealwax.

**Reason:** mail a server's rules file into a folder is as new as the Inbox's, and the bar is where the owner looks for it. The Archive is left out because mail there was put away, often unread on purpose (newsletters); Junk and Trash would count what the user doesn't want, Sent and Drafts aren't mail to read, and `\All` holds the other folders' mail again. Version 1 stays because the change only adds fields: a new version would blank every widget installed since 1.5.0 until its owner updates it, while the old widget shows the new number unchanged.

**Alternatives:** only the Inbox and the folders under it (misses servers whose filter folders sit at the top, as Fastmail's do); every folder (counts the Archive and Junk); a setting for which folders count (more to explain for one choice that fits most); version 2 (see above); the account's address in the list for an account without a label (still never in the file).

**Consequences:** the bar's number can be larger than All Inboxes'. A virtual folder that repeats other folders' mail without `\All` (a server's `\Flagged` folder, whose attribute Sealwax doesn't keep) counts that mail again; so would Gmail's labels, and Gmail isn't supported (ADR-008). An account without a label is "Account N" in the list.

## ADR-030 — 1.6.0: PGP read through the user's GnuPG; attached and decrypted messages shown from memory (2026-11-18)

**Status:** Accepted — the owner, 2026-11-18, in the chat: 1.6.0 is "Read side now" (decrypting and checking signatures; signing and encrypting on send follow in 1.6.1), decrypted mail is "Never stored", drafts of an encrypted message stay "Local only" (for the send side), and attached messages open in the reader as promised on issue #40. PGP was on PLAN's Later list; the owner moved it to 1.6.0 on 2026-11-16, and the gpg-agent direction was promised on issue #32 on 2026-11-09.

**Decision:**
- **GnuPG does the cryptography, through the user's own `gpg`, keyring and gpg-agent** (`infrastructure::pgp`). Sealwax holds no key and no passphrase; passphrases go through the agent's pinentry, hardware keys work as GnuPG does. Every run is `--batch --no-tty --status-fd 2 --no-auto-key-retrieve` (no key is fetched from a keyserver, which would tell it what was read), is killed after 5 minutes, and decryptions run one at a time so two passphrase prompts never race. Plaintext only goes through pipes; the one file written is a detached signature (public), 0600 in a 0700 folder under the runtime folder, removed after the check. `domain::pgp` is pure: what to hand GnuPG and what its status lines mean.
- **Reading:** a `multipart/encrypted` message (RFC 3156) and an inline `PGP MESSAGE` block are decrypted when the card is shown, on a thread of the reader's own (not the GTK thread, not GLib's shared pool). A `multipart/signed` signature is checked only at the root of the message or of its decrypted content, where it covers everything shown; one further down keeps "Signed · not checked". Clear-signed text is checked. S/MIME is unchanged: shown, not decrypted or checked.
- **What a signature line may say:** "checked" only when GnuPG says the signature is good, the user's keyring vouches for the key (TRUST_FULLY or TRUST_ULTIMATE), and one of the key's valid user IDs is the From address. Otherwise it says what's missing: the key isn't verified, it's someone else's key, a key the keyring distrusts, expired, revoked, not in the keyring, the content was changed, or GnuPG couldn't check it; the ones that mean "don't rely on this" warn.
- **Decrypted content is never stored:** not in the store, the blobs, the search index or a file. It lives in the reader's memory while its card is on screen (`reader::memory`), so attachment cards open and save from it; it is dropped when the next conversation is shown and decrypted again next time (gpg-agent's cache saves the passphrase). Replies quote the stored message, so they never quote decrypted text. Show Original and Save as .eml give the message as stored, encrypted; Print prints what the reader shows.
- **Attached messages (#40)** open in the reader: Open on a `message/rfc822` (or `message/global`) attachment parses it off the GTK thread and shows it as a message with an id below zero that no stored message has, under a bar with Back; Back, and Back to List (its existing keys, Escape and `u`), go up a level, and from the first level back to the stored message, so no key changes (ADR-017). Its HTML goes through the same hardened view, remote images held back. Reply, the quick reply, Unsubscribe and marking read don't apply to it; the list's commands still act on the stored message. Up to 16 levels. Something that doesn't read as a message (no From, To, Subject, Date or Message-ID) isn't opened; its card says so.
- **Headless runs never reach the user's keyring:** `tools/headless.sh` gives each run an empty `GNUPGHOME` of its own and stops its agent afterwards; unit tests build no reader GnuPG.
- **Not in the Flatpak:** the sandbox doesn't reach the user's keyring or agent, so the Flatpak looks for no `gpg` and says so where it would decrypt or check.

**Reason:** the reporter's wish and the safest place for keys: GnuPG already guards them, hardware keys included, and a second implementation holding its own copies would be one more thing to trust. Showing decrypted mail from memory only keeps the server's and the disk's copies as encrypted as the sender made them. A signature badge that says more than GnuPG and the keyring know would be worse than none.

**Alternatives:** GPGME (a C library to link and ship, for what a few `gpg` runs do); Sequoia or rPGP with keys held by Sealwax (rejected on #32: the user's keys stay where they are); decrypting only on a click (fewer pinentry prompts, but every encrypted message a click away; gpg-agent's cache already limits prompts); indexing decrypted text for search (the owner chose never stored); a new key for Back from an attached message (Back to List's Escape already means "go back").

**Consequences:** reading PGP needs GnuPG installed (`gnupg` is on every Omarchy); without it the notice says to install it. Encrypted mail isn't found by searching its text. Each time an encrypted message is shown it is decrypted again, which may ask for the passphrase again once the agent's cache expires, or for a touch on a hardware key. The Flatpak reads no PGP until a portal or a permission for the keyring is chosen. Sending signed or encrypted mail (1.6.1) builds on `infrastructure::pgp` and keeps an encrypted message's drafts local only.

### ADR-030 amendment — what "checked" stands for, and over (1.6.1, 2026-11-18)

**Status:** Accepted — the owner, 2026-11-18, after @mlamoure's report on [issue #32](https://github.com/PixDevsApps/sealwax/issues/32) (two cases reproduced with `sealwax-selftest` from v1.6.0 and GnuPG 2.4.9): the fixes ship with the PGP send side in 1.6.1.

**Decision:**
- **"Checked" needs the From address's own user ID to be valid.** GnuPG's TRUST line is about the key's primary user ID; a user ID the key's owner adds later isn't certified by anyone, yet 1.6.0 counted it. Now `domain::pgp::user_ids` keeps each user ID's validity, and `verdict` says "checked" only when a user ID with the From address has full or ultimate validity (a distrusted key still warns first); a matching user ID that isn't valid gives "key not verified".
- **Only what GnuPG checked stands under the line.** Under a clear-signed text the reader shows GnuPG's own output (`--verify --output -`: the signed text, its dash-escaping undone), not Sealwax's reading of the armour; under an inline encrypted text, what GnuPG decrypted, as before. Text around either block is left out, and a line says so ("Text outside the signed part isn't shown", or "…the encrypted part…"). When a PGP/MIME signature covers the whole message, the text around a clear-signed block is signed too and is shown.
- **Status lines on a pipe of their own** (file descriptor 3, stderr to `/dev/null`), so no log line can be read as a status line.

**Reason:** a signature line that says more than the keyring and GnuPG know is worse than none (ADR-030); both cases let someone else's words or name stand under "checked".

**Alternatives:** `--sender <From>` (GnuPG's TRUST line would then speak for that address; reading the user ID's validity says the same without depending on the option); marking the unsigned text inside the body (a marker in the text can be imitated by the text around it; a line outside the body can't).

**Consequences:** mail checked by 1.6.0 as "checked" through an added, uncertified user ID now says "key not verified". Mailing-list footers after a clear-signed text are no longer shown; Show Original has them.

### ADR-030 amendment — a PGP/MIME signature shows only its own part (2026-12-17)

**Status:** Accepted by the owner (2026-12-17).

**Decision:** of a message whose root is `multipart/signed` with a PGP signature, the reader shows the first part and those in it (`domain::pgp::signed_parts`); text, HTML and attachments beside it are left out, with GnuPG or without, and the line says "Content outside the signed part isn't shown" (it said "Text…", for clear-signed text only). `domain::pgp::work` hands a signature over for checking only when the parser's first part starts and ends where the signed bytes do; otherwise the line says "not checked".

**Reason:** RFC 1847 has nothing but the signature beside the signed part, and what stands under the line must be what GnuPG checked.

**Alternatives:** refusing to check a message with a further part (the signed part is still good, and its reader loses nothing); showing the message from the signed bytes as decrypted content is (the part numbers would no longer be the stored message's, which a large message's attachments are fetched by).

## ADR-031 — Open With: the user's own commands from config.toml (2026-11-18)

**Status:** Accepted — the owner, 2026-11-18, in the reply on [issue #39](https://github.com/PixDevsApps/sealwax/issues/39) ("I'll build it for the next release, 1.6.0, mostly as you describe"), with the reporter's proposal changed in one point (the file isn't deleted when the command exits) and one limit (not in the Flatpak). ADR-030 is kept for the PGP work of the same release.

**Decision:**
- **The list.** `config.toml` may hold `[[open_with]]` tables, each with a `name` and a `command`, read with the rest of the file (`domain::config`, `domain::open_with`) and applied whenever the file is saved, as every setting is. A mistake refuses the whole file, as every mistake does, and the previous entries stay. `name` is trimmed, at most 40 characters, without control characters, and unique ignoring case (two menu items of the same name would be told apart only by their order). `command` is a list of strings: the program, then its arguments. At most 9 tables.
- **`{file}` is required.** Every `{file}` in an argument after the program becomes the path of the message's file; it may be part of an argument (`--input={file}`); nothing else is replaced and there is no escape for it. A command without `{file}` is a mistake, not a command the path is appended to: such a command never receives the message, so it is almost always a misspelling (`{path}`, `{File}`), and appending would guess where a program wants its file. The program can't be `{file}`, empty, or start with `~` (only a shell expands it); no argument may hold NUL; a command written as one string is refused with a note that nothing splits it.
- **Where it shows.** Entry N is the action `open-with-N` (`ActionId::OpenWith1` to `OpenWith9`, Messages, on the selection): an item "Open With" and the name in the reader's More menu, in a section of its own after Show Original and Save as .eml…, and in the palette under the same title. The registry stays static, so the entries take numbered places, as Go to Account 1 to 9 do; the action is available only while its entry exists, so with no tables nothing is shown, and like Save as .eml it applies only while one message is selected. No default keys (ADR-017); `keys.toml` can bind `open-with-N`. The message menu of the list doesn't show them.
- **The file.** The message's original, the bytes Save as .eml saves (a message stored as its text parts is fetched whole first, never rebuilt), named after its subject as Save as .eml names it, is written 0600 into a new 0700 folder under `$XDG_RUNTIME_DIR/<app-id>/open-with` (0700; the cache folder without a runtime folder), as an opened attachment is. Sealwax doesn't delete it when the command ends: many programs hand the file to a window that is already open and exit at once (`xdg-open`), so it would often be gone before it was read. The folder is emptied when Sealwax next starts (by a run's first reader only, so a window opened again from background mode leaves the files a program may still be reading), and the runtime folder at logout.
- **Starting it.** Off the GTK thread, `std::process::Command` with the list as it is: no shell, the program found through `PATH` when it has no `/`, in a process group of its own, standard input, output and error on `/dev/null`; a thread waits for it so it doesn't stay a zombie, and its end is logged at debug level by the entry's number and exit code only. Sealwax doesn't report the program's success; a program that can't be started gets a toast in plain words ("Open With Archive didn't start: Sealwax can't find the program “my-archiver”…").
- **Not in the Flatpak.** The sandbox can't start the host's programs. In a Flatpak (`/.flatpak-info`, `infrastructure::sandbox::is_flatpak`) the tables are still read and checked but no Open With command is offered; the guide says why.

**Reason:** the reporter's examples (a document archive, a script that files a message and its attachments, an assistant window) are each one person's tool; a generic hook covers them without a feature for each, the way the unread file serves bar widgets (ADR-029). It stays opt-in: nothing runs unless the user writes the table. A message is hostile input, so nothing in it reaches the command but the path Sealwax made: without a shell, a subject such as `x; rm -rf ~` in the file's name stays one argument, and the absolute path can't be read as an option. The commands come only from the user's own `config.toml`, which Sealwax never fills in; whoever can write it can already run programs as the user, so the feature opens no new way in. The program's output goes nowhere so that nothing it prints about the message reaches Sealwax's log.

**Alternatives:** a command line run by `sh -c` (shell features for free, but quoting a path whose name comes from the message is where such hooks go wrong, and every user would need to get it right); deleting the file when the command exits (the reporter's proposal; breaks `xdg-open` and every program that hands over to a running window); appending the path when `{file}` is missing; one action with a parameter (`win.open-with(2)`, no fixed limit, but `keys.toml` binds plain action names, so no entry could have a key); the list's message menu as well (the reporter asked for the reader); `flatpak-spawn --host` in the Flatpak (it needs the `org.freedesktop.Flatpak` bus name, which lets the app run anything on the host and so undoes the sandbox for every user, not only those who write a table).

**Consequences:** the copies stay in the runtime folder, which is memory on most systems, until Sealwax next starts or the user logs out; a user who opens many large messages this way while Sealwax runs for days holds them all. More than 9 commands need a new decision. The tables are a promise to users who write them: `name` and `command` keep their meaning, and a later option (a working folder, an environment) is a new key. A program that starts and then fails is the user's to find out (the guide says to try the command in a terminal first).

## ADR-032 — 1.6.1: PGP on send through the user's GnuPG; encrypted drafts stay local (2026-11-18)

**Status:** Accepted — the owner, 2026-11-18, in the chat ("Usable keys, refuse if any missing", "Visible for now", "No default keys"), with the defaults and the signing key left to the reporter: @mlamoure agreed to each choice on [issue #32](https://github.com/PixDevsApps/sealwax/issues/32) and asked for a verified key over unverified ones, a choice among several unverified keys, a signing key per account, Bcc keys not named on the message and a command to attach his key; the owner took them all ("All of them"). Builds on [ADR-030](#adr-030--160-pgp-read-through-the-users-gnupg-attached-and-decrypted-messages-shown-from-memory-2026-11-18), whose "encrypted drafts local only" it carries out.

**Decision:**
- **Sign and Encrypt** are per message: toggle buttons in the composer's header and commands in the palette (`sign-message`, `encrypt-message`), with no default keys (ADR-017; `keys.toml` can bind them). A draft keeps them, and the user's picks of keys, in the store (schema v15: `drafts.pgp`, `drafts.pgp_keys`).
- **When they start on:** off for a new message, unless the account's `pgp_sign` / `pgp_encrypt` (`accounts.toml`) says otherwise; a reply (or reply all, or the quick reply) to an encrypted message starts with Encrypt on, and with Sign on when it was signed too. A forward starts with the account's defaults.
- **PGP/MIME only** (RFC 3156): signed is `multipart/signed` with a detached armoured signature over the builder's content; encrypted (signed or not) is `multipart/encrypted` with one OpenPGP message, signed and encrypted in one pass (RFC 3156 6.2), as the reader decrypts it. The header fields other than the content's, the **Subject** among them, stay outside; protected headers (RFC 9788) are a follow-up. No inline PGP is sent.
- **Recipients' keys** come from the user's keyring only (nothing is fetched): a key with a user ID of the recipient's address that can encrypt and isn't expired, revoked, disabled or distrusted (`n`). A verified one (full or ultimate validity for that user ID) is taken over unverified ones; several candidates and none picked: Send asks which, showing user IDs and fingerprints, and the pick is kept with the draft. Unverified keys are used (`--trust-model always` for that run, the choice having been made by these rules), and the composer names those recipients. A recipient without a key refuses the send and is named; there is no "send unencrypted": turning Encrypt off is the user's own step.
- **Bcc** recipients are `--hidden-recipient`: the transmitted message names no key ID of theirs. **The sender's own key** is a recipient too, so the Sent copy (the transmitted bytes plus the Bcc field, as before) can be read.
- **The signing key** is the account's `pgp_key` (a full fingerprint) for mail from the account's own address, else the one secret key with a user ID of the From address; several and none named: the send is refused with a message saying to set `pgp_key`. Not GnuPG's `default-key`, which is one for every account.
- **Where it happens:** the composer (and the quick reply) checks the keys with a `gpg --list-keys`/`--list-secret-keys` before the draft is queued, off the GTK thread, and a line under the fields says what is missing or unverified while Encrypt is on. The engine signs and encrypts when it builds the message, when the undo window ends, on a blocking thread, checking the keys again; signing waits its turn with decryptions (one pinentry at a time). A message it can't sign or encrypt (no GnuPG, a key gone, the passphrase cancelled) goes back to the drafts as failed (`SendFailure::Protection`), never out in plain text.
- **Encrypted drafts stay local:** while Encrypt is on, a draft is never uploaded to the Drafts folder (nor filed in a POP3 account's local one), and saving it with Encrypt on deletes the copies it had there; with Encrypt off again it uploads as any draft. The draft itself is in the store, as every draft is.
- **Attach My Public Key** (`attach-public-key`, palette only) attaches `gpg --export --export-options export-minimal` of the sender's key as `OpenPGP_0x<last 16 digits>.asc` (`application/pgp-keys`).
- **Not in the Flatpak:** no GnuPG is looked for there; the toggles can't be turned on and say why, and a draft marked earlier fails rather than going out unprotected.

**Reason:** the reporter's answers, and the same principle as reading: GnuPG and the user's keyring decide, and Sealwax never claims or sends more than they allow. Building at send time keeps the outbox, Undo and at-most-once sending as they are; checking first in the composer says what's wrong while the user can still fix it.

**Alternatives:** only verified keys (most imported keys aren't certified, so Encrypt would rarely work); a "Send Unencrypted" button (the reporter and the owner wanted turning Encrypt off to be deliberate); the Subject hidden as "..." (the reader would need protected headers first); signing in the composer at Send (the passphrase prompt at once, but the outbox would hold a signed message whose Date and Message-ID were fixed before Undo); per-message keys from a keyserver or WKD (a lookup tells the server who the user writes to); GnuPG's `default-key`.

**Consequences:** schema v15 (an older Sealwax refuses the store). Signing may ask for the passphrase seven seconds after Send, or later when the account was offline; cancelling puts the message back in the drafts. A draft with Encrypt on isn't on the user's other devices. Encrypted mail is larger and its Subject is readable by the servers. The trust model GnuPG uses for signatures is unchanged; only encryption runs with `always`, for keys the rules above chose.

## ADR-033 — A language choice: Fluent catalogs built into the binary (2026-12-04)

**Status:** Accepted — the owner, 2026-12-04 ("I go with all your recommendations for that"), on [issue #52](https://github.com/PixDevsApps/sealwax/issues/52); the scope change is the [ADR-013 amendment](#adr-013-amendment--a-language-choice-translations-off-the-never-list-2026-12-04) of the same day. Built in stages: (1) this decision, the lookup and the command registry's words (the main menu, the palette, the keyboard shortcuts dialog), the Language dialog and the pseudo-locale; (2) the rest of the window; (3) a Norwegian Bokmål catalog for the owner to review. zh-CN comes from #52's contributor.

**Decision:**
- **Choosing.** `config.toml`'s `[appearance] language` is `"system"` (the default) or a catalog's tag (`"en"`, `"nb"`; later `"zh-CN"`). "system" reads `LANGUAGE` (a list separated by colons, which counts only outside the C locale, as in gettext), then `LC_ALL`, `LC_MESSAGES` and `LANG`, and takes the first language with a catalog, by its language subtag (`nb_NO.UTF-8` → `nb`); none is English. On Omarchy those are what `omarchy language` sets. **Language…** (main menu, palette; no default key, ADR-017) is a dialog with "System (the language it gives now)" and each catalog by its own name; Save writes the one line into `config.toml` with `toml_edit`, keeping the rest of the file and its comments (the default file's commented line is taken in where it is), atomically and never into a file with mistakes, as `accounts.toml` is written (ADR-009 amendment, M2). It is the only line of `config.toml` Sealwax writes. **A change applies at the next start**, as the dialog says: the catalogs are fixed for the process.
- **At start,** before any thread and before GTK, Sealwax reads `config.toml` (a file with mistakes counts as "system"; the settings' first read still reports it) and, for a language chosen there, sets `LANGUAGE` for the process to it, so GTK's and libadwaita's own words (Cancel in a file chooser, a search field's placeholder) follow. With "system" the environment is left as it is.
- **Catalogs:** [Fluent](https://projectfluent.org/) (`fluent-bundle` 0.16, its concurrent bundle), one `.ftl` file per language in `ui-model/i18n/<tag>.ftl`, built into the binary (`include_str!`), so the Arch package and the Flatpak carry no locale files and every language works in both. English (`en.ftl`) is the source catalog and the fallback: a message a translation lacks, or can't format, is English's; a key English lacks shows the key (a test refuses it). Plurals and word order live in the messages (`{ $count -> [one] … *[other] … }`): a sentence is one message with its variables, never pieces joined in code. Unicode isolation marks are off (no right-to-left catalog yet; one needs a new decision). Messages have no attributes and no references to other messages; ids are kebab case, prefixed by where they show (`action-archive`, `palette-placeholder`); the registry's titles are `action-<name>`, with one message for the numbered actions (`action-go-to-account`, `$number`).
- **Where the code goes:** the lookup is `sealwax_ui_model::i18n` (pure: the catalogs are embedded, no I/O), with `tr!("id", name = value)`; the language is set once (`i18n::set_language`), and English until then, so tests read English. `domain` and `engine` don't word anything for the user: a user-facing error becomes a typed reason the app words (incrementally; log and internal strings stay English). Date patterns ("Yesterday", the order of day and month) become per-language messages.
- **Not translated:** action names (`keys.toml`, scripts), keys (Ctrl+R), the search words (`from:`, `is:unread`), settings files' keys and the comments of the files Sealwax creates (`config.toml`, `keys.toml`), Sieve, mail content. Outgoing mail's own words ("On … wrote:", a forward's header block) stay English until the owner decides whether they follow the UI language.
- **Tests:** self-tests and the `a11y-*` audits run in English whatever the desktop's language (`sealwax-selftest` pins it through `SEALWAX_TEST_LANGUAGE`, a `test-hooks` build's variable that the Sealwaxes a script starts inherit). The **pseudo-locale** (`language = "pseudo"`, never offered in the dialog) is English accented, about a third longer and in brackets (`[Ŝéàľŵàẋ ~~]`); the self-test `i18n-pseudo` runs in it (`language pseudo`) and `assert-translated` fails on a label or accessible name that didn't come through the catalogs, or a catalog's label cut short. Unit tests check that every catalog parses, holds only English's message ids, with variables English has; that every `tr!` in the workspace names an English message with exactly its variables; and that every English message is used.

**Reason:** Fluent keeps grammar (plurals, gender, word order) in the translation instead of the code, and its catalogs are text contributors can edit and review in a pull request. Building them into the binary avoids packaging locale files twice (pacman and the Flatpak) and the `bindtextdomain` paths that differ between them; the cost is each catalog's text in the binary. The lookup in the pure UI model keeps the registry's titles beside the commands and testable without GTK. Applying at the next start avoids rebuilding every widget and GTK's own words, which follow `LANGUAGE` only at start. "System" by default matches what desktop apps do and what Omarchy's language setting expects.

**Alternatives:** gettext (`.po`/`.mo`: the GNOME standard and GTK's own, but English strings as keys, plural rules in a header, and `.mo` files to install and find in two packagings); `include_str!` of gettext files with a Rust reader (no tooling gain over Fluent); switching language live (every widget rebuilt, and GTK's words would stay); a language per account; translating the settings files' comments (one file shared by everyone who edits it, and the docs quote them in English).

**Consequences:** every new user-facing string needs an English message, and a translation falls behind until its translator catches up (English shows meanwhile). The binary grows with each catalog. The self-tests stay English, so a translation's layout is checked through the pseudo-locale, not each language. Reviewing a catalog needs someone who reads the language: Norwegian the owner, zh-CN the contributor. The dialog is the first place the app writes `config.toml`.

### ADR-033 amendment — Norwegian Bokmål reviewed and kept complete (2026-12-04)

**Status:** Accepted — the owner, 2026-12-04 ("The nb looks good! … just be sure it's future proof").

**Decision:** `nb.ftl` is the owner's reviewed catalog, no longer a draft. It is **kept complete**: `i18n::COMPLETE` lists it, and `the_complete_catalogs_have_every_english_message` fails when `en.ftl` has a message it lacks, so a change that adds a word adds its Norwegian too (a contributor who doesn't write Norwegian puts the English there and says so; the maintainer translates it before merging, CONTRIBUTING.md). Other catalogs (zh-CN when it comes) may leave messages out and show English for them. The "# Note:" lines in `nb.ftl` say where a phrase goes into another sentence.

**Consequences:** every pull request that adds a user-facing word touches `nb.ftl`. English can't silently show in a Norwegian window for a word added later.

### ADR-033 amendment — Simplified Chinese, a contributor's catalog (2026-12-04)

**Status:** Accepted — the owner, 2026-12-04 ("Please merge now, and bump the version", after the review of PR #56).

**Decision:** `zh-CN.ftl` (Simplified Chinese, by @Infinifar, [PR #56](https://github.com/PixDevsApps/sealwax/pull/56)) is the third catalog, with every message `en.ftl` had when it came. It is **not** on `i18n::COMPLETE`: words added later show in English until a translation comes. "System" takes Simplified Chinese from `zh` alone and from `zh_CN`, `zh_SG` and the `Hans` script; `zh_TW`, `zh_HK` and the `Hant` script stay English, since there is no Traditional Chinese catalog. GTK's own words follow through `LANGUAGE=zh_CN:zh`.

**Consequences:** the maintainer doesn't review Chinese wording; a correction comes as a pull request from someone who reads it.

### ADR-033 amendment — key names in sentences follow the language (2026-12-18)

**Status:** Accepted — the owner, 2026-12-18 ("Yes to French key names"), on [issue #68](https://github.com/PixDevsApps/sealwax/issues/68), where a French translator asked whether sentences may say Échap, Entrée and Maj.

**Decision:** "keys (Ctrl+R)" under **Not translated** means keys as written in a shortcut. A sentence that tells someone which key to press may name it as their keyboard does ("appuyez sur Entrée", "Annuler (Échap)"). Unchanged: shortcuts written out (Ctrl+Shift+P), the key labels Sealwax fills in (`{ $keys }`, `{ $key }`: `keymap.rs` makes them, in English), the `keys.toml` syntax (`<Shift>i`, `question`) and the search words. `nb.ftl` and `zh-CN.ftl` keep their English key names until their readers want otherwise.

**Reason:** GTK's own translations already name the keys in the Keyboard Shortcuts dialog (GTK 4.24's French catalog: "Maj", "Échap."), so English names in a translated sentence were the odd ones out.

**Consequences:** a translated window can show "Maj" in a sentence and the dialog but "Shift" in a shortcut label Sealwax writes; translating those labels needs a decision of its own.

## ADR-034 — TLS crypto from aws-lc-rs, with post-quantum key exchange (2026-12-04)

**Status:** Accepted — the owner, 2026-12-04 ("perfect, I go with your recommendations"), on the recommendation made with the dependency update of the same day: rustls 0.23.48 deprecates `rustls::crypto::ring::default_provider()` ("*ring* does not support post-quantum algorithms"), so Sealwax stopped at 0.23.47. Replaces `ring` in ADR-007's lettre features and in [SECURITY.md](SECURITY.md#transport).

**Decision:**
- **One provider.** Every TLS connection Sealwax makes uses rustls with the aws-lc-rs provider, `engine::net::provider()`: IMAP, POP3 and SMTP with implicit TLS or STARTTLS, a pinned certificate's connection, and HTTPS (autodetect, Microsoft sign-in, Unsubscribe, the update check, all through `autoconfig::network::tls_config()`). Each `ClientConfig` is built with it (`builder_with_provider`). lettre's STARTTLS builds its own configuration from the process's default provider, so before lettre's first one Sealwax installs `provider()` as that default (`net::install_default_provider`, once); lettre's `aws-lc-rs` feature is only its fallback. The test servers and rcgen's test certificates use it too. `ring` is no longer built.
- **Key exchange:** rustls's default groups (`rustls` 0.23.48 or later), `X25519MLKEM768` first, then **X25519**, P-384 and P-256; cipher suites and versions are rustls's defaults (TLS 1.3 and 1.2, the same suites as with `ring`). The hello carries the hybrid's X25519 half as a second key share, so a server without ML-KEM that takes X25519 answers in the same round trip. rustls 0.23.48 moved P-384 ahead of X25519 ([its notes](https://github.com/rustls/rustls/releases/tag/v%2F0.23.48)); Sealwax keeps X25519 second, as 1.6.6 offered it, because servers that take the first of the client's groups they support then ask again for P-384, one more round trip (measured 2026-12-04, three runs each: IONOS 372 → 246 ms, GMX 132 → 89 ms to a finished handshake). The groups are upstream's; only the order is Sealwax's, and a test compares the two sets. The `prefer-post-quantum` feature does nothing since 0.23.48 and isn't used.
- **Built from source, always.** aws-lc-sys compiles AWS-LC's C and assembly with the C compiler, as ring did; on x86_64 and aarch64 Linux it needs neither CMake nor NASM. aws-lc-sys 0.47 would link an AWS-LC it finds installed on the build machine instead, so `.cargo/config.toml` sets `AWS_LC_SYS_USE_SYSTEM = "0"` for every build of the repository (the package's tarball and the Flatpak's source carry the file): every build has the same TLS code and needs no undeclared library. The PKGBUILD keeps `!lto`, now for aws-lc-sys's C code (not re-tried with GCC's LTO).
- **Tests** (`engine::net`): the provider's groups in Sealwax's order, the same set as rustls's, and the process default the same (lettre's); a handshake with an in-process server negotiates `X25519MLKEM768`; a server without it negotiates X25519 with no HelloRetryRequest; a P-256-only server still connects, after one. The testbed (Dovecot 2.4.5, Stalwart 0.16.24, Mailpit 1.31.4) runs every protocol over it.
- **Public servers** (2026-12-04, a throwaway client with the same provider, rustls and verifier: a TLS handshake on the implicit-TLS port, nothing sent after it): all 20 tried connected, with Sealwax's order. `X25519MLKEM768` with Gmail (IMAP, SMTP), Fastmail (IMAP, SMTP), Migadu and Posteo; X25519 in one round trip with Yahoo, iCloud, GMX, IONOS (IMAP, SMTP), Zoho, AOL, Purelymail, one.com and Domeneshop; P-384 after a HelloRetryRequest with Outlook.com and Microsoft 365, which choose it whatever the client's order (so in 1.6.6 too); TLS 1.2 with Rackspace (P-384) and Runbox (P-256). With rustls's order, GMX and IONOS (IMAP, SMTP) asked again for P-384.

**Reason:** staying on `ring` meant either no rustls release after 0.23.47 or silencing a deprecation on the one crate that guards every connection. Post-quantum key exchange protects mail and passwords recorded in transit today from decryption by a future quantum computer ("harvest now, decrypt later"); mail is kept for years. aws-lc-rs is rustls's default provider, the one its maintainers test first, and the browsers have sent `X25519MLKEM768` since 2024, so servers' TLS stacks have met it.

**Alternatives:** keep `ring` with `#[allow(deprecated)]` (no post-quantum key exchange, and its default provider may go in a later rustls); another rustls provider (rustls-graviola: young, x86_64 and aarch64 only; the RustCrypto provider: not at 1.0); rustls's order as it is, P-384 before X25519 (one more round trip to IONOS and GMX, measured above; nothing gained over X25519 against an attacker without a quantum computer, and the hybrid is first either way); leaving lettre's STARTTLS on aws-lc-rs's own order (one connection path that orders groups differently from the rest); a system OpenSSL through a provider crate (a runtime library the Flatpak and the package would have to agree on).

**Consequences:** the release binary grows from 32,161,600 to 34,439,208 bytes (+7.1 %; `cargo build --release -p sealwax` on `0c7f7ab` and on this change, this machine); a clean release build took 1 min 38 s and 1 min 39 s (aws-lc-sys compiles 393 C and assembly files, in parallel with the rest); a C compiler is still required, as for ring. The first hello is about 1.2 KB larger (the ML-KEM-768 share); a server or middlebox that mishandles a large hello would fail where 1.6.6 worked. None is known among the testbed's servers or the 20 public ones above; a report of one would need a fallback, which is not built. A future rustls that changes its default groups changes Sealwax's set (the test compares them) but not its order.

## ADR-035 — Load Older Mail…: back to a day or the whole folder; first_sync per account (2026-12-06)

**Status:** Accepted — the owner, 2026-12-06 ("I go with your recommendations"), on [issue #59](https://github.com/PixDevsApps/sealwax/issues/59); the scope change is the [ADR-013 amendment](#adr-013-amendment--load-older-mail-and-a-longer-first-sync-onto-the-1x-list-2026-12-06) of the same day. Amends ADR-006's first-sync window: the 90-day window stays the default.

**Decision:**
- **Load Older Mail…** is on a folder's sidebar menu (not All Inboxes'), on an account heading's menu (every folder of the account that has synced), and in the palette (the folder the list shows). Its dialog offers **Back to this day**, a day a year back at first, chosen as a day, a month and a year, each with a caption that names it for screen readers (GtkCalendar's arrows have no names, so it isn't used), or **All mail**. **Stop Loading Older Mail** takes its place in those menus while a load runs, and is in the palette. Neither has a key (ADR-017); `keys.toml` can give them one (`load-older-mail`, `stop-loading-older-mail`). A POP3 account has nothing to load (its mail is all on this computer), and the commands say so.
- **What loads:** headers and previews, as scrolling to the end of the list loads them; a message's body downloads when it is opened, as for the rest of the mail below the window. Downloading the bodies of the older mail for offline reading and full-text search is not built (the ADR-013 amendment).
- **In the engine,** the account's actor keeps a queue of loads, one per folder, and runs one step of the first after the rest of its work each time round its loop, so new mail, opened folders, commands and sending go first; controls are read between steps. A load's first step finds where it ends, under the folder's lock: `UID SEARCH UID 1:floor-1` (with `SINCE` the day for a day), the lowest UID and the count (the progress's total). Then each step fetches the next 500 headers (`OLDER_TO_BATCH`) below the folder's floor down to that UID, so the folder keeps one unbroken run of UIDs (ADR-006), and reports `OlderProgress` (stored, total, running). It ends at that UID (done; for All mail the folder is then complete, as a scroll to its start makes it), when stopped (what came in stays), or with the actor (the app quits, the account's settings change or it is removed): a load isn't resumed at the next start. A lost connection keeps it queued for the next connection; any other error stops it. A second load of a folder already loading takes the farther of the two days. A folder whose UIDVALIDITY changed, or that isn't ready, is passed over. The account-wide load skips the folders that have nothing older left and the `\All` folder (Gmail's All Mail holds the others' mail again); if none is left it answers done at once.
- **Progress** shows in the account's heading in place of its status word ("older mail 25%", the account's folders together, held below 100 % until the last ends), and a toast says how it ended: "Work: 300 older messages loaded", or "stopped after 700 older messages".
- **`first_sync`** in an account's `accounts.toml` entry: `"90 days"` (the default: 90 days, 200 to 5,000 messages per folder), `"1 year"` (365 days, at least 200 messages, no upper limit) or `"all"` (the whole folder). Edit Account has it as **Sync mail from** (not for POP3) and writes the one line with `toml_edit`, removing it for the default. A new folder's first sync uses it, and so does IDLE's window. Changing it restarts the account's sync; after the first account pass with a longer setting, the folders synced before are filled in back to it with the same loads (with their progress and toast), at each start until each folder reaches it (one `UID SEARCH` per folder once it has).

**Reason:** scrolling 200 messages at a time doesn't reach mail from years ago, and searching it needs it in the store first (the issue's case). A day, rather than a count, is how people think of "how far back". Loading in the account's own actor uses its connection and its folder locks, so a load can't race the sync or the folder's other writes, and the existing downward load keeps the store's window rule (one run of UIDs from the floor up) without a second kind of gap. Headers only keep the disk and the time in proportion: a header and preview are a small part of a message with attachments.

**Alternatives:** keep scrolling only (the issue's complaint); a second connection per load (servers limit connections per account, and the folder lock would still serialise it); a count instead of a day; one setting for every account in `config.toml` (accounts differ: a work account's archive, a newsletter address); downloading bodies too (much more disk and time; later, if asked for); resuming loads after a restart (more state to keep for a command the user can run again).

**Consequences:** a large `"all"` first sync takes longer before the folder is first complete, and the store grows with every header loaded (not measured). A load only runs while the account is connected, and one folder at a time per account. Checked with the fake IMAP server's three flavours (engine tests: back to a day, the whole folder, stopping, a longer `first_sync` filling in folders synced before) and the app's scripted self-tests; **not** run against the Docker testbed or a real server.

## ADR-036 — A local encrypted backup: one age file, restored only into an empty profile (2026-12-15)

**Status:** Accepted — the owner, 2026-12-15 ("go with your recommendations"): the `age` crate, downloaded IMAP mail included, Open With commands off until kept, offline changes dropped, 12 characters at least, and export and restore released together. Released in 1.8.0 (2026-12-16). For [issue #54](https://github.com/PixDevsApps/sealwax/issues/54); the scope is the [ADR-013 amendment](#adr-013-amendment--a-local-encrypted-backup-onto-the-1x-list-2026-12-15) of the same day. Decided by the owner already: local only; one file, always encrypted with a passphrase, in the [age](https://age-encryption.org/v1) format; passwords and sign-in tokens left out; restore only into an empty profile, with every file checked before anything is moved into place; the same file for the Arch package and the Flatpak.

**Decision:**

*The file*
- **A tar archive inside an age file,** named `sealwax-2026-12-15.tar.age` by default. `age -d FILE | tar x` opens it without Sealwax. Not compressed: there is no decompression bomb to defend against, and the format needs no second library.
- **In this order:** `manifest.json` (format number, Sealwax version, database schema version, date, the accounts' names and servers, counts and the total size), the settings files, `store.sqlite`, the message files as `blobs/ab/cd/<SHA-256>` in rising order, and last `end.json` (what was really written, the SHA-256 of every settings file and of the database, and the message files that were missing or damaged on the old computer). A message file's name is already its SHA-256, so the manifest doesn't list them.
- **A strict reader and writer of Sealwax's own,** a small subset of POSIX tar: regular files at known paths, with pax records only for a long path or a size of 8 GiB or more. Anything else is refused: links, devices, folders, unknown or repeated paths, `..`, a wrong order, data after the end.
- **Versions:** `format` is 1 and rises only when an older Sealwax could not read the file correctly. Every later Sealwax reads every earlier format. An older database is brought up to date by the ordinary migrations. A newer format or database is refused with "update Sealwax first".
- **Encryption:** age's passphrase (scrypt) recipient through the `age` crate, behind one small module. The work factor is fixed at 2^18 (256 MiB of memory), not fitted to the computer's speed, so a backup from a fast computer opens on a slow one. Restore accepts at most 2^20 (1 GiB) and refuses more before doing the work, so a hostile file can't exhaust memory. The passphrase is typed twice, has at least 12 characters, is never stored, and can't be recovered.

*Making it*
- **What goes in:** the database's own tables; every message file they refer to, downloaded IMAP mail included; `config.toml`, `keys.toml`, `accounts.toml`, `rules/`, `signatures/`, and `layout.toml` (the saved searches). **What stays out:** everything in the keyring, GnuPG keys, the search index, the cache, logs, the account journal, start at login, default-app settings, and the unread-count file.
- **The database is copied table by table** into a new file, inside one read transaction, on a thread and a connection of its own. Sync, sending and the window go on meanwhile. It is not `VACUUM INTO`: half the database is the search index, which a restore must not trust and rebuilds anyway.
- **Message files are held while the export runs:** a deletion waits in the blob store until the export ends, and storing the same bytes again cancels the waiting deletion. A crash while holding leaves at most files nobody refers to.
- **A missing or damaged message file doesn't stop the export.** One that is gone or can't be read is left out; one whose bytes no longer match its name goes in as it is, because that shows only once it has been written, and a restore leaves it out. Both are recorded in `end.json` and told to the user. A settings file or a rules or signatures folder that can't be read does stop it, as does an `accounts.toml` with a mistake, which no restore would take: such a backup would look whole.
- **The file appears only when it is whole.** It is written beside the target as `<name>.part`, synced and then renamed, so an older backup by that name stays until the new one is safe. A `.part` file that isn't an unfinished backup is never touched.
- **Progress, Cancel and quitting:** progress by bytes; Cancel and quitting remove the unfinished file and the temporary copy. The dialog can be closed and the main window too: the export goes on until it is done, and Quit asks before it stops one. An unfinished file can't pass for a whole one, because age marks the last chunk.

*Restoring it*
- **The file is untrusted input,** whoever it came from: encryption shows that its maker knew the passphrase, nothing more. Everything is unpacked into a private folder beside the real data and checked there. Nothing is used until the whole age file has been read to its end and `end.json` agrees.
- **The backup's database is never opened as Sealwax's own.** Sealwax creates a new database with its own schema at the backup's version, copies the known columns of the known tables into it with the backup attached as untrusted, and then migrates and checks it. Triggers, views and extra tables in the backup have no effect. A missing table or column, damage SQLite finds, rows that refer to nothing, and message files that aren't the ones the mail names refuse the backup. A count that is off does not, since a store lives with one: it is corrected, and what can't be is logged.
- **A review page before anything is moved:** the date, each account with its servers, the amount of mail, what is missing, and the commands under Open With. Those commands are left switched off in the restored `config.toml`, commented out at its end, unless the user keeps them; no other setting runs a program. A settings file with mistakes goes in as it is and is named on the page, but one that isn't TOML at all goes in commented out whole, because correcting it could switch on a command nobody was asked about. Only an `accounts.toml` with mistakes stops the restore.
- **Old secrets are removed:** anything the keyring still holds under a restored account's name is deleted before the account connects, so a made-up `accounts.toml` can't send a stored password to another server. The account journal names each restored account until that is done, and every use of a secret looks there first: with a locked keyring the account has no password, and once it is unlocked the old one is deleted before it can be read. Without a keyring the entry stays for a start that has one.
- **Moving into place survives a crash at any point.** When all is checked and on disk, the settings are copied to a hidden folder beside where they go, so that what can fail for want of space fails while there is a window to say so; then a `ready` mark is written and Sealwax restarts. The start waits for the old process to end and then, before it reads settings or opens the database, moves the parts into place one by one, `accounts.toml` last. These are only renames, and every step can be repeated. A crash before the mark leaves the empty profile as it was; a crash after it is finished by the next start. If a step fails, Sealwax doesn't open a profile that may be half moved, and the next start tries again.
- **Only into an empty profile:** no account in `accounts.toml` and none in the database, looked at before the mark is written and again by the start, which otherwise gives the restore up and leaves the profile alone. Settings files already there are kept beside the new ones as `*.before-restore`, a dotfile manager's link as a link.

*Nothing is sent twice, and old changes aren't replayed* (done on the copy during restore, so it holds for every backup)
- **No mail leaves by itself after a restore.** Every message that was waiting or being sent becomes **uncertain**, the state Sealwax already has for a send it can't account for, with its own explanation: the old computer may have sent it since. The user chooses Send Again (the same bytes and Message-ID), It Was Sent, or Back to Drafts. One whose message wasn't built yet goes back to a draft, marked the same way. A future scheduled send must be held the same way.
- **A copy still owed to the Sent folder** is looked for by Message-ID in the whole folder before it is added.
- **Waiting changes to mail are dropped** (read, star, move, delete made offline and not yet on the server), and the messages shown as the server last had them. Weeks later, such a change could delete or move mail the user has since dealt with.
- **Drafts** that have a copy on the server are not uploaded, and no server copy is deleted, until the user edits them. A draft that never reached the server is uploaded as usual.
- **Sync goes on from where the backup was,** as on a computer that was switched off: a changed UIDVALIDITY starts that folder again, and everything newer comes in as new mail. Mail whose file is missing is downloaded again.
- **POP3:** the record of what was downloaded comes along, so nothing is fetched twice. A message whose file is missing from the backup loses that record, so it is downloaded again if the server still has it and is never deleted there. The review page says that two computers on the same POP3 account split its mail when the account deletes from the server.

*Where it lives*
- `domain`: the manifest, the path rules and the version rules, with no I/O. `infrastructure`: age, tar, the copy, the hold, the export and the restore, on standard threads. `engine`: removing old secrets, as a new entry in the account journal. `app`: the two dialogs and the restart. **Export Backup…** is in the main menu and the palette (`export-backup`), **Restore from a Backup…** in the setup assistant (`restore-backup`); neither has a key (ADR-017).

**Reason:** the file format is the part that can't be changed once people have backups, so it is made of two public formats that will still open if Sealwax doesn't. Settling unsent mail at restore rather than at export is what makes it safe: a backup may be a year old, and only the computer that restores it knows that it was restored. Using the uncertain state adds no second set of rules for sending. Copying rows into a database Sealwax built itself removes a whole class of attack, and the same copy routine serves both directions.

**Measured** (2026-12-15, a throwaway program, 24 threads, NVMe, btrfs; 100,000 generated messages, 667 MiB of message files, schema v15):

| What | Result |
| --- | --- |
| The database, search index included | 231 MB |
| `VACUUM INTO` with another connection writing (two runs) | 0.94 and 0.40 s, 219 MB; the writer's p99 16 and 20 ms, its slowest commit 27 ms |
| Copying every table but the search index into a new file, indexes included (no writer running) | 0.62 s, 103 MB; `integrity_check` and `foreign_key_check` clean |
| The age passphrase at 2^18, 2^20 and 2^21 | 0.41 s and 258 MiB; 1.7 s and 1.0 GiB; 3.4 s and 2.0 GiB. With the limit at 2^20, a 2^21 file is refused in under 0.1 ms |
| Encrypting 2 GiB to disk; decrypting it | 2.9 s; 1.7 s |
| Unpacking 100,000 message files with GNU tar, then one `syncfs` | 4.5 s + 0.5 s |

An age file made by the crate was opened by a separate short decryptor (Python) written from the specification, and GNU tar listed its contents. A cut-short file, a changed byte and a wrong passphrase were each refused. Not checked: the `age` tool itself. *Checked in stage 3 (the same day):* saving through the Flatpak's file portal, where writing `<name>.part` and renaming it works unchanged (TESTING.md). *Checked in stage 4 (the same day):* 100,000 messages read, rebuilt and checked in 7.4 s with at most 262 MiB of memory, and a restored profile run by the engine against a stand-in mail server, which was offered nothing to send (TESTING.md). *Checked in stage 5 (the same day):* `kill -9` before every step of preparing and moving, and two crashes in a row at every pair of steps of the move; each ended in the old profile or the new one (TESTING.md). *Checked in stage 6 (2026-12-16):* a profile backed up, emptied and restored in the app itself with the real restart, where the same process became a new Sealwax and opened the restored mail (`tools/restore-restart.sh`, in CI since); the same in a Flatpak, also one the session bus had started; and a backup taken from a Flatpak to a package build and back (TESTING.md).

*As built in stage 6 (2026-12-16):*
- **The restart is an `exec`** of Sealwax's own program once the application has ended, not a child process: a Flatpak ends with its first process. The new one is started with a hidden option, `--restarted`, which makes it wait until the old one has left the session bus and then run the app itself instead of asking the bus to start another. It leaves the language the old one had set, and collects the old one's ended child processes (WebKit's), which would otherwise stay as zombies.
- **`exec` keeps the process but not its locks:** the old one holds the data folder's lock to its end, so nothing else can open the profile between the two.
- **When the start can't finish,** the window that says so is an application without the bus name, so a `mailto:` link clicked meanwhile isn't answered by it. Try Again finishes the restore there and then starts Sealwax the same way, with the links it was given; the toast "Backup restored" doesn't show after that.
- **The commands the review page shows** are cut at 4,000 characters, not at the 200 of other texts, so nothing at the end of one goes unseen without being marked as cut.

**Alternatives:** `VACUUM INTO` (simpler to call, twice the size, and it carries the index nobody may trust); SQLite's backup API (starts again whenever another connection writes); copying the database file and its WAL (not consistent while sync runs); a zip or a format of our own (`age` and `tar` wouldn't open it); zstd inside (generated mail shrank to 29 %, but real mail is largely attachments that are already compressed; a later format can add it); the `tar` crate (its long-name handling reads sizes the archive chooses, and only a small part of it is needed); an implementation of age's passphrase mode of our own (about 8 new crates instead of 74, for cryptographic code we would have to maintain; the file would be identical, so this can change later); holding the outbox in a new state (a second path through the code that must never send twice); restoring into a profile with mail (merging two histories of the same accounts); finishing the restore without a restart (a second path beside the one a crash needs anyway).

**Consequences:** the `age` crate (0.13.0, MIT or Apache-2.0, MSRV 1.87, beta by its own word) adds 74 packages to the lock file with its default features off, most of them for recipients Sealwax doesn't use. `cargo deny`'s licence, source and ban checks pass with them; the advisory check adds one notice, `basic-toml` unmaintained (RUSTSEC-2026-0374), used at build time only. The effect on the binary's size isn't measured. An export needs free space for the copied tables beside the mail, and a restore for the whole backup. A FAT32 stick can't hold a backup over 4 GiB; the error says so. Search covers less of the mail that was never downloaded until it is opened, because the index held more of its preview than the database does. age files can't be added to, so every export is a whole one. A forgotten passphrase means the backup is lost. SECURITY.md has a row for a hostile backup file and a section on backups, and the user guide a chapter.

**Tests it must pass:** `kill -9` at points through an export and before and after each step of moving into place; a set of hostile files (paths, links, sizes, order, a cut-short file, a huge work factor, triggers in the database, commands in the settings) and a fuzz target for the reader; an export while sync writes and deletes; no secret in any file; every outbox state restored with the fake SMTP server seeing nothing sent; POP3 without duplicates or deletions; a kept backup from each schema version from the first release on; package to Flatpak and back.

**Build order,** each a reviewable change: (1) the format: manifest, tar, age, fuzz target; (2) the export without a window: copy, hold, kill tests; (3) Export Backup…; (4) reading, checking and rebuilding a backup in its private folder, with the rules for unsent mail; (5) moving into place, old secrets, crash tests; (6) Restore from a Backup…, the restart, the guide. Released together, after (6): until a restore has been proven, the format is not fixed.
