[English](README.md) | Bahasa Indonesia

# HardcorezLearn

**Aplikasi desktop belajar pribadi offline-first & multi-sumber** berbasis **Tauri 2 (Rust + WebView2)** dan **Preact + TypeScript**. Menyatukan materi resmi Tier-1 terverifikasi (Keamanan Siber, STEM, dan Bahasa) ke dalam satu library SQLite + FTS5 lokal dengan mesin belajar aktif: **FSRS-5 spaced repetition**, **Highlight-to-Card**, **Pembaca PDF/Markdown/Audio/Video dengan A–B Loop**, **Coding Sandbox terisolasi**, dan **Peta Penguasaan**.

Versi: **v0.6.0** · Platform: **Windows 11 (Desktop)** · Default Penyimpanan Offline: `D:\HardcorezLearnData`

## Fitur Utama

- **Provenance Ketat & Tanpa Konten Karangan:** Setiap kartu wajib terhubung ke sumber terverifikasi (`tier1` atau `personal`), institusi, lisensi, lokasi persis (`page` / `section` / `start_ms`), dan kutipan *verbatim*. Satu klik langsung melompat kembali ke sumber asli.
- **Satu Antrean Review FSRS-5 (`Review Hari Ini`):** Penjadwalan **FSRS-5** murni di Rust (19 parameter) lintas semua domain dengan pintasan keyboard (`Spasi` buka jawaban, `1–4` nilai), kartu *cloze* (`{{c1::...}}`), deteksi **leech** otomatis, dan tombol **tandai masalah** untuk menjeda kartu ambigu.
- **5 Adapter Sumber Terverifikasi (`Library`):**
  1. **Paket Docs & Media Lokal:** Impor PDF, Markdown, HTML, Audio, Video, atau arsip `.zip` lokal (deduplikasi SHA-256, proteksi Zip-Slip, indeks heading ke FTS5).
  2. **Katalog Materi Resmi Tier-1 (`Simpan Full Offline`):** 22 kursus 1-klik siap tarik (OWASP Top 10 EN & ID, API Security, ASVS, Cheat Sheets, WSTG, MASTG, MIT Missing Semester, MDN HTTP/Security/Learn Web, JS Algorithms, The Rust Book, Rust by Example, serta 8 buku Wikibooks lintas CyberSec, STEM, Bahasa & Matematika SD), **Cari & Simpan Materi Apa Saja** (Wikibooks & Wikipedia EN/ID/JA/ES/FR/DE), **Simpan Repo GitHub Publik Apa Saja (Offline)**, dan unduh PDF langsung dari **Open Textbook Library**.
  3. **Bridge Channel Offline Kolibri:** Baca channel SQLite Kolibri lokal (Khan Academy, CK-12, PhET) secara *read-only* tanpa scraping.
  4. **Kurikulum Coding & Local Runner:** 8 lab terverifikasi (termasuk Vulnerable-to-Patch SQLi, XSS, password hashing PBKDF2 + salt, SSRF IP guard, serta Rust & Exercism) + importer `canonical-data.json` Exercism, menjalankan **Python**, **Node.js**, dan **Rust `rustc`** di temp dir terisolasi dengan **timeout 5 detik**, `CREATE_NO_WINDOW`, dan batas output **64 KB**.
  5. **Paket Kursus Terbuka (`.imscc`):** Impor arsip IMS Common Cartridge dari OpenLearn, Saylor Academy, dan kampus terbuka lainnya.
- **Pembaca & Terjemahan Offline Hover (`Pembaca`):** Renderer Markdown bebas XSS dengan tabel, format Wikimedia terstruktur (MathML/pecahan/tabel) + blok langkah persamaan, tombol 1-klik **Rapikan Ulang (Online)** untuk halaman Wikimedia tersimpan, Daftar Isi bab, **Tandai Selesai**, viewer PDF `pdf.js`, pemutar audio/video (`hclmedia://` Range, **A–B Loop**), panel **Highlight-to-Card**, serta mode baca multibahasa tersimpan offline (**Hover Kalimat Asli** / **Dwibahasa Bertumpuk**) lengkap dengan glosarium teknis offline 40 istilah.
- **Pencarian Teks Penuh Offline (SQLite FTS5):** Cari isi seluruh dokumen secara instan dengan tombol lompat 1-klik ke bagian yang cocok.
- **Peta Penguasaan (Role → Gated Stats):** Pelacak kompetensi universal (`Baca + Retensi + Bukti`, bobot dapat dikustomisasi) dengan role bawaan (*Beginner Cybersecurity Engineer* & *Rust Systems Foundations*), **Coverage Gap** jujur, pengingat **Perlu Asah Ulang** FSRS-5, **Role/Skill Custom**, penautan aset lokal, dan pencatatan **Artefak Rubrik / Bukti Eksternal**.
- **Jadwal & Kunci Fokus (`Jadwal & Fokus`):** Jadwal belajar mingguan atau sekali jalan dan kunci fokus cepat dengan peringatan 60 detik sebelum mengunci, fullscreen always-on-top, auto-refocus Win32 saat `Alt+Tab`, kunci navigasi ke modul target, syarat buka kunci anti-curang (waktu aktif minimal + penyelesaian nyata), riwayat sesi fokus, serta Buka Darurat berfriksi tinggi (tunggu 15 detik + alasan ≥15 karakter). Berjalan saat aplikasi terbuka (tanpa auto-start OS / system tray).
- **AI Lokal Opsional (Nonaktif Default):** Hanya terhubung ke Ollama lokal (`127.0.0.1` / `localhost`, tanpa kredensial eksternal). Setiap draf AI wajib lolos verifikasi substring verbatim di Rust dan menunggu di tab **Perlu Persetujuan** sebelum masuk antrean FSRS.
- **Antarmuka Dwibahasa & Dual Tema:** English (default) ↔ Bahasa Indonesia, **Warm Paper Light** & **Deep Slate Dark**, tipografi native Windows 11, tanpa pemotongan teks (*ellipsis*).

## Tech Stack

- **Desktop Shell:** Tauri `2.13.1` (Rust `1.101`, WebView2)
- **Backend Rust:** `rusqlite 0.32` (SQLite bundled + FTS5), **FSRS-5** murni Rust, `reqwest 0.12` (native Windows TLS), `sha2 0.10`, `zip 2.2`, `rfd 0.15`, `serde` / `serde_json`, `chrono 0.4`
- **Frontend:** Preact `10`, TypeScript `5.8`, Vite `6` (`pnpm`), CSS semantik murni (tanpa Tailwind / UI kit)
- **Modul Lazy-Loaded:** `pdfjs-dist 5.7` (PDF viewer) & CodeMirror `6` (`python`, `javascript`, `rust`, `one-dark`)

## Prasyarat & Cara Menjalankan (Windows PowerShell)

Kebutuhan: Rust (`rustc`/`cargo`), Node.js `22+`, `pnpm`, VS 2022 Build Tools, WebView2 Runtime, dan opsional Python `3.11+` untuk lab Python.

```powershell
# Mode pengembangan (otomatis set PATH dan CARGO_TARGET_DIR = D:\cargo-target)
.\dev.ps1

# Build binary release standalone, pasang ke D:\HardcorezLearnData\bin\HardcorezLearn.exe,
# dan buat/perbarui shortcut Start Menu "Hardcorez Learn"
.\build.ps1
```

Pemeriksaan manual:

```powershell
pnpm install
pnpm build

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location src-tauri
cargo test --lib
cargo check
```

## Struktur Proyek

```text
HardcorezLearn/
├── build.ps1 / dev.ps1          # Skrip build rilis & launcher dev
├── src-tauri/src/
│   ├── ai.rs                    # AI Ollama lokal opsional + verifier kutipan verbatim
│   ├── config.rs                # AppSettings (%APPDATA%\HardcorezLearn\settings.json)
│   ├── db.rs                    # Migrasi SQLite v5, FTS5, FSRS, mastery & tabel jadwal
│   ├── focus.rs                 # Scheduler belajar, refocus guard Win32 & sesi fokus anti-curang
│   ├── fsrs.rs                  # Scheduler FSRS-5 murni Rust (19 parameter)
│   ├── media.rs                 # Protokol hclmedia:// aman + HTTP Range
│   ├── roles.rs                 # Role track universal & skor gated mastery
│   ├── runner.rs                # Runner subprocess Python/Node/Rust terisolasi
│   ├── translate.rs             # Cache terjemahan offline & glosarium teknis dwibahasa
│   └── adapters/                # local_pack, oer_catalog, wikimedia, kolibri, coding_curriculum, imscc
└── src/
    ├── pages/                   # TodayReview, Library, Reader, CodingSandbox, MasteryMap, ScheduleFocus, AddCard, ItemsTriage, SettingsSources
    ├── components/              # reader/ (Markdown, PDF, Media), coding/ (CodeMirror 6), Icons, ProvenanceBadge
    ├── api/                     # Wrapper invoke Tauri + mock pratinjau browser
    ├── i18n/                    # en.ts (default) & id.ts
    └── styles/                  # tokens.css & app.css
```

## Versioning

Menggunakan Semantic Versioning di `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, dan [CHANGELOG.md](CHANGELOG.md). Versi aktif: **`v0.6.0`**.

## Lisensi

Lisensi proyek belum ditentukan (belum ada file `LICENSE` di repository ini). Materi Tier-1 yang diunduh tetap tunduk pada lisensi masing-masing sumber asal (Public Domain, CC BY 4.0, CC BY-SA 4.0, MIT, Apache-2.0); materi CC BY-NC-SA dan hak cipta institusi hanya untuk penggunaan belajar pribadi offline.
