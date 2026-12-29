English | [Bahasa Indonesia](README.id.md)

# HardcorezLearn

**Offline-first, multi-source personal desktop learning desk** built with **Tauri 2 (Rust + WebView2)** and **Preact + TypeScript**. It unifies verified Tier-1 educational materials (Cyber Security, STEM, and Languages) into a single local SQLite + FTS5 library paired with an active study engine: **FSRS-5 spaced repetition**, **Highlight-to-Card**, **local PDF/Markdown/Audio/Video Reader with A–B Loop**, **sandboxed Coding Labs**, and a **Mastery Map**.

Version: **v0.6.0** · Platform: **Windows 11 (Desktop)** · Offline Storage Default: `D:\HardcorezLearnData`

## Key Features

- **Strict Provenance & Zero Unverified Filler:** Every learning item is bound to a verified source (`tier1` or `personal`), institution, license, exact location (`page` / `section` / `start_ms`), and a mandatory `verbatim_quote`. One click jumps straight back to the source passage.
- **Unified FSRS-5 Review Queue (`Today's Review`):** Pure-Rust **FSRS-5** (19 parameters) scheduling across all domains with keyboard shortcuts (`Space` reveal, `1–4` rate), cloze deletions (`{{c1::...}}`), automated **leech** detection, and issue **flagging** that pauses questionable cards.
- **5 Modular Verified Source Adapters (`Library`):**
  1. **Local Docs & Media Pack:** Import local PDF, Markdown, HTML, Audio, Video, or `.zip` packs (SHA-256 deduplication, Zip-Slip protection, FTS5 heading indexing).
  2. **Official Tier-1 Course Catalog (`Save Full Course Offline`):** 22 ready-to-pull 1-click courses (OWASP Top 10 EN & ID, API Security, ASVS, Cheat Sheets, WSTG, MASTG, MIT Missing Semester, MDN HTTP/Security/Learn Web, JS Algorithms, The Rust Book, Rust by Example, plus 8 Wikibooks textbooks across CyberSec, STEM, Languages & Elementary Math), **Instant Topic Search & Save Offline** (Wikibooks & Wikipedia in EN/ID/JA/ES/FR/DE), **Save Any Public GitHub Docs Repo Offline**, and **Open Textbook Library** direct PDF saving.
  3. **Kolibri Offline Channel Bridge:** Read local Kolibri SQLite channels (Khan Academy, CK-12, PhET) strictly read-only without scraping.
  4. **Verified Coding Curriculum & Local Runner:** 8 starter labs (incl. Vulnerable-to-Patch SQLi, XSS, salted PBKDF2 password hashing, SSRF IP guard, plus Rust & Exercism) + Exercism `canonical-data.json` importer, running **Python**, **Node.js**, and **Rust `rustc`** in isolated temp dirs with a **5s timeout**, `CREATE_NO_WINDOW`, and **64 KB** output cap.
  5. **Open Course Package (`.imscc`):** Import IMS Common Cartridge archives from OpenLearn, Saylor Academy, and similar open universities.
- **Reader & Multi-Language Offline Hover Helper (`Reader`):** XSS-safe Markdown renderer with tables, MathML-friendly Wikimedia formatting + step-by-step equation cards, 1-click **Re-fetch Clean Format** for saved Wikimedia pages, Chapter Outline, **Mark Complete**, lazy `pdf.js` PDF viewer, HTML5 audio/video (`hclmedia://` Range streaming, **A–B Loop**), docked **Highlight-to-Card**, and offline-cached multi-language reading with **Hover Original** / **Bilingual Stacked** modes + 40-term offline technical glossary.
- **Offline Full-Text Search (SQLite FTS5):** Instant cross-document search with 1-click jump to the matching passage.
- **Mastery Map (Role → Gated Stats):** Universal competence tracker (`Read + Retain + Prove`, customizable weights) with built-in roles (*Beginner Cybersecurity Engineer* & *Rust Systems Foundations*), honest **Coverage Gaps**, FSRS-5 **Rusty/Decay** alerts, **Custom Roles/Skills**, asset linking, and **Rubric Artifact / External Proof** logging.
- **Schedule & Focus Lock (`Schedule & Focus`):** Recurring weekly or one-time study schedules and instant focus locks with a 60s pre-lock warning, fullscreen always-on-top window guard, Win32 auto-refocus on `Alt+Tab`, in-app target pinning, anti-cheat minimum active foreground time + real goal verification, session history, and a high-friction Emergency Unlock (15s cooldown + ≥15-char reason). Runs while the app is open (no OS auto-start / tray daemon).
- **Optional Local AI (Disabled by Default):** Connects exclusively to local Ollama (`127.0.0.1` / `localhost`, zero credentials). Every AI-drafted card must pass Rust substring verification against the source document and waits in **Pending Approval** before entering FSRS review.
- **Bilingual UI & Dual Themes:** English (default) ↔ Bahasa Indonesia, **Warm Paper Light** & **Deep Slate Dark**, native Windows 11 typography, zero truncated ellipsis.

## Tech Stack

- **Desktop Shell:** Tauri `2.13.1` (Rust `1.101`, WebView2)
- **Backend Crates:** `rusqlite 0.32` (bundled SQLite + FTS5), pure-Rust **FSRS-5**, `reqwest 0.12` (native Windows TLS), `sha2 0.10`, `zip 2.2`, `rfd 0.15`, `serde` / `serde_json`, `chrono 0.4`
- **Frontend:** Preact `10`, TypeScript `5.8`, Vite `6` (`pnpm`), pure semantic CSS (zero Tailwind / UI framework)
- **Lazy-Loaded Modules:** `pdfjs-dist 5.7` (PDF viewer) & CodeMirror `6` (`python`, `javascript`, `rust`, `one-dark`)

## Prerequisites & Commands (Windows PowerShell)

Requirements: Rust (`rustc`/`cargo`), Node.js `22+`, `pnpm`, VS 2022 Build Tools (for compiling Tauri/SQLite), WebView2 Runtime, and optionally Python `3.11+` for Python coding labs.

```powershell
# Development mode (auto-configures PATH and CARGO_TARGET_DIR = D:\cargo-target)
.\dev.ps1

# Build standalone optimized release binary, install to D:\HardcorezLearnData\bin\HardcorezLearn.exe,
# and register the "Hardcorez Learn" Start Menu shortcut
.\build.ps1
```

Manual checks:

```powershell
pnpm install
pnpm build

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location src-tauri
cargo test --lib
cargo check
```

## Project Structure

```text
HardcorezLearn/
├── build.ps1 / dev.ps1          # Release install & dev launcher scripts
├── src-tauri/src/
│   ├── ai.rs                    # Optional local Ollama + strict verbatim verifier
│   ├── config.rs                # AppSettings (%APPDATA%\HardcorezLearn\settings.json)
│   ├── db.rs                    # SQLite v5 migrations, FTS5, FSRS, mastery & schedule tables
│   ├── focus.rs                 # Study scheduler, Win32 refocus guard & anti-cheat focus sessions
│   ├── fsrs.rs                  # Pure-Rust FSRS-5 scheduler (19 parameters)
│   ├── media.rs                 # Path-safe hclmedia:// protocol with HTTP Range
│   ├── roles.rs                 # Universal role tracks & gated mastery scoring
│   ├── runner.rs                # Sandboxed Python/Node/Rust subprocess runner
│   ├── translate.rs             # Offline sentence translation cache & bilingual technical glossary
│   └── adapters/                # local_pack, oer_catalog, wikimedia, kolibri, coding_curriculum, imscc
└── src/
    ├── pages/                   # TodayReview, Library, Reader, CodingSandbox, MasteryMap, ScheduleFocus, AddCard, ItemsTriage, SettingsSources
    ├── components/              # reader/ (Markdown, PDF, Media), coding/ (CodeMirror 6), Icons, ProvenanceBadge
    ├── api/                     # Tauri invoke client + non-Tauri browser preview mock
    ├── i18n/                    # en.ts (default) & id.ts
    └── styles/                  # tokens.css & app.css
```

## Versioning

Semantic Versioning is tracked in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and [CHANGELOG.md](CHANGELOG.md). Current version: **`v0.6.0`**.

## License

License has not yet been specified (no `LICENSE` file exists in this repository). Downloaded Tier-1 materials retain their own upstream licenses (e.g., Public Domain, CC BY 4.0, CC BY-SA 4.0, MIT, Apache-2.0); CC BY-NC-SA and institutional materials are intended strictly for private offline personal study.
