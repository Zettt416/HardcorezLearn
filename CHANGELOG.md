# Changelog

## [v0.6.0] - 2026-12-29

### Added
- **Study Scheduler & Firm Focus Lock Session (`Schedule & Focus`, SQLite Migration v5):**
  - Schedule recurring weekly study blocks (e.g., Mon–Fri `07:00–08:00`) or one-time dated sessions directly in SQLite (`study_schedules`, `focus_sessions`), plus instant **Quick Focus Lock Now** sessions.
  - **60-Second Pre-Lock Warning Banner:** warns you before a scheduled block begins so you can save work in other apps, with a 1-click **Lock & Start Focus** option.
  - **Window Lockdown & Auto-Refocus Guard (`src-tauri/src/focus.rs`):** fullscreen + always-on-top, disables Close/Minimize/Alt+F4 while locked, and runs a lightweight `650ms` Win32 user-space refocus loop (`ForceForeground`) that pulls `HardcorezLearn` back to the front on `Alt+Tab` while counting debounced escape attempts — **without** killing other apps or installing global keyboard hooks.
  - **In-App Navigation Lock & Anti-Cheat Unlock Gates:** hides the sidebar during locked sessions and pins the user to the target (`Single Module`, `Course / Collection`, `FSRS Review Queue`, `Coding Lab`, or `Any Study View`). Supports `Time & Goal (Strict)`, `Goal + Min Active Time`, and `Timer Only` unlock modes; goal modes require both real completion (`asset_progress`, `review_logs`, or passed `coding_attempts`) **and** focused foreground active study time.
  - **High-Friction Emergency Unlock:** 15-second mandatory cooldown + required reason (`>= 15` chars), logged as `Broken` in Focus Session History.
  - Note: Windows auto-start / system tray daemon was intentionally omitted per request — schedules auto-trigger whenever `HardcorezLearn` is open.

## [v0.5.3] - 2026-12-29

### Fixed
- **Structured Wikimedia HTML + MathML Conversion (`wikimedia.rs`):**
  - Switched `fetch_page_markdown` from lossy `prop=extracts&explaintext=1` to `action=parse&prop=text&disableeditsection=1` with a clean dependency-free converter (falling back to improved `explaintext=1` with proper paragraph breaks when needed).
  - Preserves **MathML fractions** (`(untung / hargapembelian) × 100%`), subscripts (`U₂`), exponents (`r^(n − 1)`), square roots (`√(...)`), and inequalities (`a < b`), converts real HTML tables to GFM Markdown tables, respects `<ol start="N">`, strips MediaWiki TOC/edit links/navboxes, and keeps accidental-indent math `<pre>` lines readable instead of raw code blocks.
- **Reader Formatting & Math-Step Polish (`MarkdownView.tsx` & `Reader.tsx`):**
  - Existing saved Wikimedia chapters immediately render cleanly without collapsing paragraphs into walls of text: preserves `<ol start={N}>` numbering (splits back when a list resets to `1.`), handles tight numbered markers (`1.Hamidah`), groups `Jawab:` and equation lines into clean `.md-steps` cards (`tabular-nums`), and collapses redundant inline whitespace.
  - Added 1-click **Re-fetch Clean Format / Rapikan Ulang (Online)** button in the Reader bar for already-saved Wikimedia Markdown pages (updates local file + SHA-256 + FTS5 index while keeping cards and progress intact).
  - Fixed reading-language `<select>` right padding (`32px`) so the custom chevron never overlaps option labels.

## [v0.5.2] - 2026-12-29

### Added
- **Live Material Preview Before Downloading (`Library → Course Catalog`):**
  - Added read-only **Preview** panels (zero disk writes until saved) rendered with the safe `MarkdownView` engine across all 3 discovery workflows:
    1. **Wikibooks & Wikipedia Search:** previews chapter list sample + Markdown excerpt of the page (falling back to the first subchapter when a book cover is short).
    2. **Verified Course Chapters (`Pick Chapters`):** inline **Preview** button on every chapter row.
    3. **Custom Public GitHub Docs Repo:** **Preview Files** lists discovered Markdown files with per-file **Preview** excerpts before pulling the repo offline.

## [v0.5.1] - 2026-12-29

### Improved
- **Form Controls, Dropdown Chevrons & Alignment Polish:**
  - Replaced native `<select>` arrows app-wide with a clean theme-aware SVG chevron (`appearance: none`, balanced right padding) and matched `<input>`/`<select>` heights (`min-height: 38px`).
  - Added `.field-header` + `.link-action` so inline actions (`+ New Collection`, `+ New Asset`) align flush on the exact baseline with field labels in `Add Card` and `Library → Import Local`.
  - Hid empty locator badges (`[—]`) in `ProvenanceBadge`, added sticky `Live Card Preview` with clean muted placeholder copy, constrained `.composer-layout` width (`1180px`), and smart-defaulted `Add Card` to the first source that already contains collections.

## [v0.5.0] - 2026-12-29

### Added
- **Zero-Friction Instant Topic Pull (`Library → Course Catalog`, Wikibooks & Wikipedia):**
  - Search any subject across **EN / ID / JA / ES / FR / DE** directly inside the app via official Wikimedia MediaWiki APIs (CC BY-SA 4.0) with quick-pick chips (`Cryptography`, `Linux Guide`, `Arithmetic`, `Linear Algebra`, `Python`, `Japanese`, `Kriptografi (ID)`, `Matematika (ID)`).
  - Save any single article or full multi-chapter **Wikibooks** textbook offline in 1 click, automatically converted to clean Markdown with headings, FTS5 indexed, and opened straight in `Reader` (compatible with Hover Translation & Highlight-to-Card).
- **Default 1-Click Verified Catalog Expanded (12 → 22 Courses):**
  - Added **MDN Learn Web Development (HTML/CSS/JS)**, **JavaScript Algorithms & Data Structures (MIT)**, and 8 ready-to-pull **Wikibooks** courses (*Cryptography*, *Linux Guide*, *Python Programming*, *Linear Algebra*, *Calculus*, *Japanese*, *English in Use*, *Arithmetic & Fractions*).
  - Added **Languages** and **Education** filter pills to Course Catalog.

## [v0.4.0] - 2026-12-29

### Added
- **Source Expansion (`Library → Course Catalog`):**
  - Expanded verified Tier-1 catalog from **7 → 12 official courses**, adding **OWASP Top 10:2021 (Bahasa Indonesia)**, **OWASP MASTG (Mobile Security)**, **MIT Missing Semester (Linux & CLI)**, **MDN Web Docs — HTTP & TLS Guides**, and **MDN Web Docs — Web Security** (using GitHub subtree trees to avoid truncation).
  - Updated `Networking, HTTP & Linux CLI` skill auto-match patterns and catalog recommendations in *Beginner Cybersecurity Engineer* so downloading MIT Missing Semester & MDN HTTP Guides closes that gap offline.
  - Added **Save Any Public GitHub Docs Repo Offline** (`owner/repo`, optional branch/subfolder, up to 120 Markdown files, strictly `raw.githubusercontent.com`).
  - Upgraded **Open Textbook Library** search to extract direct `PDF` links and **Save PDF Offline** (with `%PDF-` magic-byte check and private/loopback blocking).
- **Multi-Language Offline Reading & Hover Comprehension Helper (`Reader`, SQLite Migration v4):**
  - Added permanent offline sentence-translation cache (`asset_translations` table), supporting local Ollama (`127.0.0.1` only when enabled) and free MyMemory API fallback with 420-byte chunk limits.
  - Added **Reading Language** selector (`Original`, `ID`, `EN`, `JA`, `ES`, `FR`, `DE`, `ZH`, `KO`, `AR`), **Hover Original** vs **Bilingual Stacked** modes, and an interactive **Sentence Inspector Popover** showing the verbatim original sentence, instant 40-term offline technical glossary, on-demand plain-language explanation, and 1-click capture to Card quote.

## [v0.3.1] - 2026-12-29

### Improved
- **Flexible Domain / Category Tags:** Replaced hardcoded 4-option domain `<select>` menus in `Mastery Map` (New Role) and `Sources & Settings` (Add Source) with free-text category inputs plus quick-pick chips (`Cyber Security`, `STEM`, `Languages`, `Education`, `Other`), preserved as-is by the backend (`roles.rs`) and `domainLabel()`.
- **Clear Field Guidance & Manual Lab Linking:** Added explicit helper notes clarifying that `Description` is display-only guidance while `Auto-match keywords` and manual links control module matching, plus a **Link any coding lab** picker in `Mastery Map`.

## [v0.3.0] - 2026-12-29

### Added
- **Universal Role → Gated Mastery Engine (`Mastery Map`, SQLite Migration v3):**
  - RPG-inspired competence system (`Target Role → Required Skills/Stats → Read + Retain + Prove`) that scales cleanly to any profession (Cyber Security, Rust/STEM, Elementary Math Teacher, University Lecturer, Languages, etc.).
  - **Gated Hard Caps (default `2 / 3 / 5 = 10`, customizable per skill):** reading alone caps at **Exposure (`≤ 2`)**, FSRS-5 recall builds **Theory (`≤ 5`)**, and **Prove** (coding patch labs, rubric-checked artifacts, or external real-world proofs) unlocks **Mastered (`6–10`)**.
  - **Honest Coverage Gaps & FSRS Decay:** skills without linked local resources remain honestly counted as `Coverage Gap` with 1-click links to the Course Catalog, local asset linker, and recommended external labs. Reviewed skills whose retrievability drops below 75% surface a `Rusty` reminder.
  - Built-in starter roles: **Beginner Cybersecurity Engineer (AppSec & Web)** (6 skills, with Networking & Linux CLI honestly marked as a `Coverage Gap`) and **Rust Systems Foundations** (3 skills), plus **+ New Role / + Add Skill / Link Any Library Asset / + Log Practical Proof** (Rubric Artifact with substantive ≥ 20-char notes & External Proof).
- **4 New Vulnerable-to-Patch Security Labs (`Coding Sandbox`, 4 → 8 Labs):**
  - `owasp-sqli-login-patch` (Python SQLite parameterized query patch)
  - `owasp-xss-output-escape` (JavaScript HTML entity output escaping)
  - `owasp-password-hash-upgrade` (Python salted PBKDF2-HMAC + constant-time verify)
  - `owasp-ssrf-ip-guard` (Python outbound URL & private/metadata IP blocklist)
  - Verified in unit tests that starter code fails exploit tests while patched solutions pass.
- **Reader & Sidebar Polish:**
  - Grouped Sidebar navigation into **Study**, **Practice & Progress**, and **Manage**.
  - Centered, balanced Reader reading column (`860px` when card panel hidden) with unified edge-to-edge H2 dividers, prose, and tables, larger reading typography (`15px / 1.75`), unified **Chapter Nav + Mark Complete** strip, inline **Chapter Outline (TOC)** for multi-heading chapters, contextual highlight action bar (replacing permanent bordered hint), and **Scenario Prompt Starters** inside Highlight-to-Card.

## [v0.2.2] - 2026-12-29

### Fixed
- **Offline Markdown Reader (`MarkdownView`):**
  - Added **GFM table** parsing and rendering (header, alignment, row striping/hover, full reader width with horizontal scroll for wide tables) so OWASP comparison and factor tables render cleanly instead of collapsing into one paragraph.
  - Added safe **inline link** rendering (`[label](url)` and `<https://...>`, allowing only `http://` / `https://` URLs; relative `.md` links and unsafe schemes render safely as plain text without raw brackets or XSS risk).
  - Fixed **multi-line and loose bullet/numbered lists** so indented continuation lines and blank-line-separated items stay inside the same list.
  - Added **horizontal rule** (`---`, `***`, `___`), **strikethrough** (`~~text~~`), `<br>` line-break tags, and leading **YAML frontmatter** stripping.
  - Cleaned Kramdown/Pandoc attribute blocks (`{: ... }`, `{ width="..." }`) and offline-unavailable relative image tags (`![icon](assets/...)`), and converted linked images (`[![alt](img)](url)`) into clean text links.

## [v0.2.1] - 2026-12-29

### Added
- **1-Click "Save Full Course Offline" Catalog (`Library → Course Catalog`):**
  - Expanded verified Tier-1 catalog to **7 full downloadable courses**: OWASP Top 10:2021, OWASP API Security Top 10 (2023), OWASP ASVS 5.0, OWASP Cheat Sheet Series, OWASP WSTG, The Rust Programming Language Book, and Rust by Example.
  - Switched catalog listing to GitHub's single-request Recursive Tree API (`parse_github_tree_json`) with proper nested path support and natural chapter ordering.
  - Added concurrent batch downloading (`download_full_course`, batch size 6) with live progress events (`catalog-download-progress`), incremental sync skipping already-saved files, and persistent **Saved Offline ✓ · N chapters** status badges.
- **Chapter-by-Chapter Offline Reader (`Reader`):**
  - Added Prev Chapter / chapter dropdown / Next Chapter navigation bar when reading any multi-chapter saved offline course.

## [v0.2.0] - 2026-12-29

### Added
- **Phase 2 — Adapter #1 (Local Docs & Media Pack) + Reader/Player:**
  - Native file, folder, and `.zip` pack importer (`src-tauri/src/adapters/local_pack.rs`) with SHA-256 deduplication, Zip-Slip blocking (`enclosed_name()`), and heading-chunk FTS5 indexing.
  - Custom `hclmedia://` protocol (`src-tauri/src/media.rs`) with strict path canonicalization and RFC 9110 HTTP Range streaming.
  - Offline **Library** & **Reader** with XSS-safe Markdown viewer, lazy-loaded `pdf.js` PDF viewer, HTML5 audio/video player (`0.75x–1.5x`, **A–B Loop**, timestamp bookmark → listening card), and docked **Highlight-to-Card** composer.
  - One-click **Open Source** jump from review cards straight to the exact section, page, or timestamp.
- **Phase 3 — Adapter #2 (Official Tier-1 Catalog & Selective Downloader) + Global FTS5 Search:**
  - Strict HTTPS Tier-1 URL allowlist (`src-tauri/src/adapters/oer_catalog.rs`) for OWASP Cheat Sheet Series, OWASP Top 10:2021, The Rust Book, Open Textbook Library API, MITRE ATT&CK, and NIST.
  - Selective checkbox downloader and global **Offline FTS5 Search** with 1-click jump to Reader.
- **Phase 4 — Adapter #4 (Verified Coding Curriculum + Local Sandbox Runner):**
  - Sandboxed subprocess runner (`src-tauri/src/runner.rs`) for Python, Node.js, and Rust (`rustc`) with `CREATE_NO_WINDOW`, RAII temp dir cleanup, **5s timeout + kill**, and **64 KB** output cap.
  - SQLite Migration v2 (`coding_tasks`, `coding_attempts`), 4 verified starter labs, Exercism `canonical-data.json` importer, and lazy-loaded **CodeMirror 6** editor UI (`Coding Sandbox`).
- **Phase 5 — Adapter #3 (Kolibri Bridge) + Adapter #5 (`.imscc`) + Mastery Map:**
  - Strictly read-only local Kolibri channel scanner/importer (`src-tauri/src/adapters/kolibri.rs`).
  - IMS Common Cartridge (`.imscc`) package importer (`src-tauri/src/adapters/imscc.rs`) with manifest title extraction and Zip-Slip protection.
  - **Mastery Map** page grounded in FSRS-5 stability, retrievability, and coding lab pass rates.
- **Phase 6 — Optional Local AI (Strict Grounding) & Bilingual Docs:**
  - Disabled-by-default local Ollama draft assistant (`src-tauri/src/ai.rs`, localhost-only) with Rust verbatim substring verification and **Pending Approval** (`draft`) queue in `Items & Triage`.
  - Added bilingual `README.md`, `README.id.md`, and `CHANGELOG.md`.

### Fixed
- Fixed `MarkdownView` hiding its selection toolbar inside `CodingSandbox`.
- Fixed singular/plural badge formatting (`1 card` vs `N cards`) in `Library` and `Reader`.
- Fixed duplicate `get_mastery_report` switch branch in browser preview `mock.ts`.

## [v0.1.0] - 2026-12-29

### Added
- **Phase 1 — Foundation:**
  - Tauri 2 + Preact + TypeScript + Pure Semantic CSS shell (Warm Paper Light & Deep Slate Dark, EN default / ID switchable).
  - SQLite + FTS5 schema v1, pure-Rust **FSRS-5** (19-parameter) scheduler, leech detection, issue flagging, provenance-required card composer, and 5 built-in Tier-1 sources.
  - Start Menu installation via `build.ps1` (`D:\HardcorezLearnData\bin\HardcorezLearn.exe`) and `dev.ps1`.
