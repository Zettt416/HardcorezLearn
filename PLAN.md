# HardcorezLearn — Blueprint & Rencana Pengembangan

> **Platform Desktop Belajar Pribadi Multi-Sumber Offline-First** — Aplikasi desktop berbasis **Tauri 2 (Rust + Web UI)** yang menyatukan berbagai **sumber materi Tier-1 terverifikasi** (universitas, lembaga pendidikan resmi, dan dokumentasi pembuat standar) ke dalam **1 library offline lokal** dan **1 mesin belajar aktif** (**FSRS Spaced Repetition**, **Highlight-to-Card**, **Audio/Video Study Player**, **Coding Sandbox**, dan **Peta Penguasaan**). Terpisah dari `HardcorezMindTraining` (yang fokus pada latihan kognitif & strategi).

---

## 1. Visi, Prinsip Kualitas & Batasan Tegas

### Tujuan & Cakupan
- **Pengguna & Mode:** Penggunaan pribadi (*single-user*), **100% offline-first** setelah materi diunduh atau diimpor. Tanpa login, tanpa cloud sync, tanpa fitur sosial maupun monetisasi.
- **Konsep Utama:** Bukan sekadar app flashcard atau pembaca PDF biasa, melainkan **1 mesin belajar terpadu** di atas banyak sumber resmi yang sudah dipilih secara selektif untuk disimpan offline.

### Aturan Emas Kualitas Materi (*Strict Verified Only*)
| Kategori | Sumber | Status |
| :--- | :--- | :---: |
| **Universitas & lembaga resmi** | **NIST** (SP 800 / CSF 2.0), **CISA**, **MITRE ATT&CK**, **MIT OCW** (termasuk 6.858 Computer Systems Security), **Boneh & Shoup** (*Applied Cryptography*), **OpenStax** (Rice Univ.), **Open Textbook Library** (Univ. of Minnesota), **Harvard CS50**, **Univ. of Helsinki MOOC.fi**, **OpenLearn** (The Open University UK), **Saylor Academy**, **The Japan Foundation *Irodori***, serta channel resmi **Kolibri** (Khan Academy, CK-12, PhET) | **Diterima (Tier-1)** |
| **Pembuat standar / bahasa resmi** | **OWASP** (Top 10, ASVS, WSTG, Cheat Sheets), **The Rust Book**, **Python Official Docs**, **MDN Web Docs**, **TypeScript Docs**, **Exercism (`problem-specifications` MIT)** | **Diterima (Tier-1)** |
| **Materi berlisensi milik sendiri** | Buku PDF/EPUB atau kursus resmi yang dibeli user sendiri secara lokal | **Diterima (Pribadi)** |
| **Crowdsourced / acak / karangan AI** | Wiki terbuka (Wikipedia, Wiktionary, Tatoeba), deck `.apkg` komunitas tanpa verifikasi, atau pelajaran karangan AI dari "pengetahuannya sendiri" | **Ditolak** |

### Jaminan Provenance & Anti-Miskonsepsi
- **Metadata sumber wajib:** Setiap sumber menyimpan institusi verifikator, tier kualitas, lisensi, URL asal, dan tanggal sync/impor.
- **Tautan 1-ke-1 ke sumber asli:** Setiap kartu atau latihan **wajib** menyimpan `asset_id`, lokasi persis (`page` / `heading_anchor` / `timestamp_ms`), dan kutipan *verbatim* (`verbatim_quote`) — **1 klik langsung lompat ke halaman/detik asalnya**.
- **Status verifikasi per item:**
  - `draft` — khusus hasil bantu AI opsional; **belum** masuk antrean review.
  - `verified` — sudah dipastikan sesuai kutipan sumber resmi & aktif di antrean FSRS.
  - `flagged` — ditandai salah/ambigu saat review; otomatis keluar sementara dari antrean sampai diperbaiki.
- **Deteksi *Leech* Otomatis:** Kartu yang terlalu sering gagal diingat (mis. `lapses >= 5`) otomatis ditandai untuk dicek ulang formulasinya (ambigu, kepanjangan, atau kurang konteks), bukan diulang membabi buta.

### Batasan Lisensi & Etika
- Untuk pemakaian pribadi offline, kombinasi sumber di atas aman.
- Materi berlisensi **CC BY-NC-SA** atau hak cipta institusi (seperti Khan Academy via Kolibri, MIT OCW, dan *Irodori*) **tidak boleh didistribusikan ulang** ke publik maupun digunakan secara komersial.
- **Tidak** melakukan scraping situs berbayar/tertutup (Coursera, Udemy, dll.) maupun API lama Khan Academy yang sudah ditutup sejak 2020.

---

## 2. Arsitektur Multi-Sumber Offline ("Verified Source Adapters")

Agar tidak berubah menjadi belasan scraper rapuh, sumber luar dikelompokkan ke dalam **5 tipe adapter modular** berdasarkan format datanya, lalu semuanya dinormalisasi ke **1 format library lokal**.

```mermaid
flowchart TD
    subgraph SRC["5 Modular Verified Source Adapters (Selective Download / Local Import)"]
        A1["Adapter 1: Official Docs & Media Pack (PDF, EPUB, MD, MP3, MP4)"]
        A2["Adapter 2: OER Catalog API & Official Git Repos (Open Textbook, OpenStax, Rust, MDN)"]
        A3["Adapter 3: Kolibri Channel Bridge (Khan Academy, CK-12, PhET via SQLite lokal)"]
        A4["Adapter 4: Verified Coding Curriculum (Exercism MIT, CS50, MOOC.fi)"]
        A5["Adapter 5: Open Course Package (.imscc - OpenLearn, Saylor Academy)"]
    end

    subgraph LIB["1 Unified Offline Library (D:\HardcorezLearnData)"]
        DB["SQLite + FTS5 Full-Text Index (Provenance, Lisensi, Relasi Bab)"]
        MEDIA["Media Store Lokal (PDF, Audio MP3, Video MP4, Asset)"]
    end

    subgraph ENG["1 Mesin Belajar Aktif (Tauri 2)"]
        RDR["Reader & Media Player (pdf.js, A-B Loop, Timestamp Bookmark)"]
        CARD["Highlight-to-Card (Wajib Kutipan Verbatim & Lokasi)"]
        FSRS["Antrean Review Hari Ini (Algoritma FSRS + Deteksi Leech)"]
        RUN["Coding Sandbox Lokal (CodeMirror 6 + Subprocess Runner)"]
        MAP["Peta Penguasaan (Berbasis Stabilitas FSRS & Skor Test)"]
        AI["AI Opsional Terikat Sumber (Nonaktif Default, Inbox Approval)"]
    end

    A1 --> DB
    A2 --> DB
    A3 --> DB
    A4 --> DB
    A5 --> DB
    A1 --> MEDIA
    A2 --> MEDIA
    A3 --> MEDIA
    A5 --> MEDIA

    DB --> RDR
    MEDIA --> RDR
    RDR --> CARD
    CARD --> FSRS
    DB --> RUN
    FSRS --> MAP
    RUN --> MAP
    DB --> AI
    AI --> CARD
```

### Detail 5 Tipe Adapter Modular (Dibangun Bertahap)
| Adapter | Format | Sumber Terverifikasi | Catatan Teknis |
| :--- | :--- | :--- | :--- |
| **1. Official Docs & Media Pack** | PDF, EPUB, Markdown, MP3, MP4 lokal | **NIST SP 800 / CSF 2.0**, **CISA**, **Boneh & Shoup** PDF, **MIT OCW 6.858**, **OpenStax PDF**, **Japan Foundation *Irodori*** (PDF + MP3 asli), buku/kursus pribadi | Prioritas domain: Cyber Security, lalu STEM & Bahasa |
| **2. OER Catalog API & Official Git Repo** | JSON API + repo Git/ZIP resmi | **OWASP** (Top 10 / ASVS / WSTG / Cheat Sheets), **MITRE ATT&CK** STIX/JSON, **Open Textbook Library API** (`open.umn.edu`), **OpenStax `osbooks-*`**, **The Rust Book**, **Python Docs**, **MDN `mdn/content`**, **TypeScript Docs** | Pilih judul/bab spesifik via *selective download* |
| **3. Kolibri Channel Bridge** | Database SQLite + media lokal **Kolibri** | **Khan Academy** (video + soal Perseus), **CK-12**, **PhET Simulations** | Jalur resmi, legal, & offline tanpa scraping Khan Academy |
| **4. Coding Curriculum & Test Suite** | Markdown + JSON/test suite | **Exercism (`problem-specifications` MIT)**, **Harvard CS50**, **Univ. of Helsinki `mooc.fi`** | Langsung terhubung ke runner kode lokal |
| **5. Open Course Package (`.imscc`)** | *IMS Common Cartridge* (`.imscc` / ZIP) | **OpenLearn**, **Saylor Academy**, dan kampus terbuka lain | Standar paket kursus lintas universitas |

> **Wajib *Selective Offline Download*:** Jangan pernah mengunduh seluruh katalog sekaligus (Khan Academy + OpenStax penuh bisa memakan puluhan hingga ratusan GB). User selalu memilih **buku, mata kuliah, atau bab tertentu** yang memang mau dipelajari.

---

## 3. Mesin Belajar Aktif & Modul Fitur

### A. Satu Antrean "Review Hari Ini" (FSRS)
- Menggabungkan item dari semua sumber resmi (*Irodori*, CS50, OpenStax, The Rust Book, Khan Academy) dalam **1 jadwal FSRS** yang sama.
- Mendukung filter cepat per sumber/topik bila sedang ingin sesi fokus, batas kartu baru harian, dan target sesi pendek terstruktur (melawan *doomscrolling* & *burnout*).

### B. Reader, Media Player & *Highlight-to-Card*
- **PDF & Dokumen (`pdf.js` + Markdown/HTML Viewer):** Sorot paragraf → **1 klik** ubah menjadi *Flashcard* atau *Cloze* dengan `asset_id`, nomor halaman/heading, dan `verbatim_quote` terisi otomatis.
- **Audio/Video Study Player (`<audio>`/`<video>` lokal):**
  - Kontrol kecepatan (`0.75x`, `1.0x`, `1.25x`, `1.5x`).
  - **A-B Loop** — krusial untuk *shadowing* audio asli *Irodori* dan mengulang bagian sulit di video kuliah.
  - *Timestamp Bookmark* → buat kartu *listening*/konsep yang langsung lompat ke detik tersebut.

### C. Modul Bahasa Terverifikasi
- Kartu kosakata, pola kalimat, dan tata bahasa dapat menempel langsung ke klip audio penutur asli (mis. MP3 *Irodori* dengan rentang waktu mulai–selesai).
- Mendukung mode **listening-first** (putar audio dulu sebelum teks tampil) serta *cloze* kalimat asli.

### D. Modul Coding Sandbox (Praktik Nyata)
- Editor ringan **CodeMirror 6** (lebih irit memori daripada Monaco).
- **Subprocess Runner lokal** memakai runtime yang sudah terpasang di PC ini (**Python 3.11**, **Node.js 22**, dan **Rust `rustc`/`cargo`**).
- Pengaman wajib: **timeout `5 detik`**, direktori temp terisolasi per eksekusi, dan batas ukuran output `stdout`/`stderr` agar kode *infinite loop* tidak membekukan aplikasi.

### E. Peta Penguasaan (*Mastery Map*)
- Menampilkan peta penguasaan per sumber, kursus, dan bab berdasarkan **metrik nyata** (*FSRS stability & retrievability*, rasio lulus test coding), bukan sekadar checklist "sudah dibuka".

### F. AI Tambahan Opsional (Phase 6 — *Strict Grounding*)
- **Default nonaktif** — seluruh fitur inti aplikasi bekerja 100% tanpa AI.
- Mendukung **Ollama lokal** (offline) atau API key via environment/config lokal (**dilarang hardcode kredensial**).
- **Anti-halusinasi:** AI hanya menerima teks dari bab sumber resmi di library untuk menyusun draft soal/kartu, dan wajib menyertakan `verbatim_quote` + nomor halaman/anchor. Backend Rust memverifikasi kecocokan substring kutipan terhadap teks sumber (tolak otomatis bila tidak cocok), lalu semua hasil masuk inbox **`Perlu Persetujuan`** sebelum boleh masuk antrean FSRS.

---

## 4. Tech Stack Minimal (`ponytail`) & Strategi Storage PC Ini

### Tech Stack
| Layer | Pilihan | Alasan |
| :--- | :--- | :--- |
| **Desktop Shell** | **Tauri 2** (Rust + WebView2 bawaan Windows 11) | UI konten kaya (PDF, audio/video, editor kode) dengan RAM jauh lebih irit dibanding Electron — penting untuk laptop RAM **16 GB** |
| **Backend Rust** | `rusqlite` (bundled + **FTS5**), **pure-Rust FSRS-5** (19 parameter, tanpa ML/burn crate berat), `serde` / `serde_json`, `chrono` | SQL langsung + migrasi terversi sederhana (tanpa ORM berat), minim dependency & cepat dikompilasi |
| **Frontend** | **Preact + TypeScript + Vite (`pnpm`)**, Pure Semantic CSS (tanpa Tailwind/UI kit, font sistem Windows 11) | Runtime ~3 KB, konsumsi RAM minimal di laptop **16 GB**, tetap rapi & estetik |

### Strategi Disk Khusus PC Ini
Karena kondisi disk terukur menunjukkan **`C:` sisa ~32.8 GB** dan **`D:` sisa ~271.2 GB**:
- **Repo kode:** `C:\Users\Zeke\Documents\code\HardcorezLearn`
- **Offline Library Storage (`library_dir` default):** **`D:\HardcorezLearnData`** (bisa diubah di menu Pengaturan)
- **Build Artifact Rust/Tauri:** Arahkan **`CARGO_TARGET_DIR = "D:\cargo-target"`** agar folder `target/` tidak memenuhi drive `C:`

---

## 5. Skema Database SQLite Inti & Struktur Proyek

### Skema Tabel Inti (SQLite + FTS5)
```sql
-- Institusi / provider terverifikasi (OpenStax, Japan Foundation, CS50, Kolibri, dll.)
CREATE TABLE sources (
  id INTEGER PRIMARY KEY,
  slug TEXT UNIQUE NOT NULL,
  name TEXT NOT NULL,
  verifier_org TEXT NOT NULL,        -- e.g. 'The Japan Foundation', 'Rice University'
  trust_tier TEXT NOT NULL,          -- 'tier1' | 'personal'
  license TEXT NOT NULL,             -- e.g. 'CC BY 4.0', 'CC BY-NC-SA', 'Institution Terms'
  origin_url TEXT,
  adapter_type TEXT NOT NULL,        -- 'local_pack' | 'oer_git' | 'kolibri' | 'coding' | 'imscc'
  synced_at TEXT
);

-- Buku, mata kuliah, atau paket latihan di dalam sebuah sumber
CREATE TABLE collections (
  id INTEGER PRIMARY KEY,
  source_id INTEGER NOT NULL REFERENCES sources(id),
  title TEXT NOT NULL,
  external_id TEXT,
  version_label TEXT,
  local_root_path TEXT
);

-- File materi fisik di D:\HardcorezLearnData (PDF, MD, HTML, MP3, MP4, soal coding)
CREATE TABLE assets (
  id INTEGER PRIMARY KEY,
  collection_id INTEGER NOT NULL REFERENCES collections(id),
  title TEXT NOT NULL,
  asset_type TEXT NOT NULL,          -- 'pdf' | 'markdown' | 'html' | 'audio' | 'video' | 'coding_task'
  rel_path TEXT NOT NULL,
  checksum_sha256 TEXT,
  meta_json TEXT                     -- durasi, jumlah halaman, test suite path, dll.
);

-- Item belajar (flashcard, cloze, listening, soal coding) — wajib terikat provenance
CREATE TABLE learning_items (
  id INTEGER PRIMARY KEY,
  asset_id INTEGER NOT NULL REFERENCES assets(id),
  item_type TEXT NOT NULL,           -- 'flashcard' | 'cloze' | 'listening' | 'coding'
  prompt TEXT NOT NULL,
  answer TEXT NOT NULL,
  locator_json TEXT NOT NULL,        -- { page?, heading?, start_ms?, end_ms? }
  verbatim_quote TEXT NOT NULL,      -- kutipan asli untuk cek akurasi 1-klik
  origin TEXT NOT NULL,              -- 'human' | 'official' | 'ai_assisted'
  verify_status TEXT NOT NULL        -- 'draft' | 'verified' | 'flagged'
);

-- State penjadwalan FSRS & riwayat review
CREATE TABLE fsrs_cards (
  item_id INTEGER PRIMARY KEY REFERENCES learning_items(id),
  due_at TEXT NOT NULL,
  stability REAL NOT NULL DEFAULT 0,
  difficulty REAL NOT NULL DEFAULT 0,
  reps INTEGER NOT NULL DEFAULT 0,
  lapses INTEGER NOT NULL DEFAULT 0,
  state INTEGER NOT NULL DEFAULT 0,
  is_leech INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE review_logs (
  id INTEGER PRIMARY KEY,
  item_id INTEGER NOT NULL REFERENCES learning_items(id),
  rating INTEGER NOT NULL,           -- 1 Again, 2 Hard, 3 Good, 4 Easy
  reviewed_at TEXT NOT NULL,
  elapsed_ms INTEGER
);

-- Pencarian teks penuh offline lintas seluruh buku/catatan/transkrip
CREATE VIRTUAL TABLE assets_fts USING fts5(
  asset_id UNINDEXED,
  title,
  locator,
  body
);
```

### Struktur Folder Proyek
```text
HardcorezLearn/
├── PLAN.md
├── package.json
├── vite.config.ts
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs
│       ├── db/                    # Koneksi SQLite, migrasi terversi, query FTS5
│       ├── fsrs/                  # Wrapper algoritma FSRS & deteksi leech
│       ├── adapters/              # Adapter 1–5 (modular per format sumber)
│       ├── runner/                # Subprocess coding runner (timeout 5s + temp sandbox)
│       └── ai/                    # Opsional Ollama/API + validator substring kutipan
└── src/
    ├── pages/                     # TodayReview, Library, Reader, Coding, Mastery, Settings
    └── components/
        ├── reader/                # PDF viewer (pdf.js), Markdown viewer, A-B Loop player
        ├── review/                # Card reviewer, badge provenance, flag & leech actions
        └── coding/                # CodeMirror 6 editor & panel hasil test case
```

---

## 6. Arah Desain UI/UX (*Calm Focused Study Desk*)

- **Bahasa Antarmuka:** **English (`en`) default**, dapat langsung diganti ke **Bahasa Indonesia (`id`)** melalui menu Pengaturan atau toggle cepat di sidebar (tersimpan di `settings.json`).
- **Palet & Tipografi:** Dua tema ramah baca jangka panjang — *Warm Paper Light* (default sesi baca siang) dan *Deep Slate Dark* (malam). Menggunakan font native Windows 11 (`Segoe UI Variable Text` + `Cascadia Mono`), seluruh metrik review/retensi/waktu wajib **`tabular-nums`**, ikon vektor bersih tanpa label emoji.
- **Tanpa Teks Terpotong (*Zero Ellipsis*):** Dilarang memotong judul kursus, nama institusi, atau isi kartu dengan `text-overflow: ellipsis` / `truncate`. Gunakan *wrap* multi-baris rapi atau tata letak dua baris agar konteks sumber selalu terbaca utuh.
- **Badge Provenance Persisten:** Setiap layar baca dan kartu review selalu menampilkan **institusi verifikator + lisensi + tombol 1-klik *"Buka Sumber Asli"***.
- **Skill Pendamping Saat Sesi Coding UI:** Terapkan `ui-ux-pro-max`, `impeccable`, `improve-ui`, dan `ponytail`.

---

## 7. Status Toolchain PC Ini & Roadmap Phase 1–6

### Status Toolchain Terukur (dicek `2026-12-29`)
- **`rustc 1.101.0` & `cargo 1.101.0`:** **Sudah terpasang** di `%USERPROFILE%\.cargo\bin` *(catatan: di sesi shell tertentu folder ini belum masuk `PATH` otomatis)*.
- **`Node.js v22.23.3`, `npm`, & `pnpm 10.20.0`:** **Sudah terpasang**.
- **`Python 3.11.0`:** **Sudah terpasang** (siap dipakai runner coding lokal).
- **WebView2 Runtime:** Sudah tersedia di Windows 11.

Persiapan sesi PowerShell sebelum `cargo` / `pnpm tauri dev`:
```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "D:\cargo-target"
rustc --version; cargo --version; node --version; pnpm --version; python --version
```

### Roadmap Implementasi
- **[x] Phase 1 — Fondasi Tauri 2 + SQLite + FSRS + Unified Review Queue**
  - Setup Tauri 2 + Preact/TS/Vite (`pnpm`), migrasi SQLite + FTS5, konfigurasi `library_dir` default ke `D:\HardcorezLearnData`.
  - Form tambah kartu manual lengkap dengan provenance, antrean *"Review Hari Ini"* (FSRS-5), deteksi *leech*, dan tombol *flag*.
  - **Verifikasi:** `cargo test` (jadwal FSRS & migrasi DB), `pnpm build`.
- **[x] Phase 2 — Adapter #1 (Official Docs & Media Pack) + Reader/Player + Highlight-to-Card**
  - Impor paket PDF/Markdown/HTML/MP3/MP4/ZIP resmi, PDF viewer (`pdf.js`), Markdown reader aman XSS, dan Highlight-to-Card.
  - Audio/Video player lokal via `hclmedia://` (HTTP Range) dengan **A-B Loop** dan *timestamp bookmark*.
  - **Verifikasi:** Lolos 12 unit test (termasuk traversal/Range/Zip-Slip/SHA-256) + cek visual Chrome DevTools.
- **[x] Phase 3 — Adapter #2 (OER Catalog API & Official Git Repos) + Selective Download + FTS5 Search**
  - Integrasi allowlist resmi (**OWASP Cheat Sheet Series**, **OWASP Top 10:2021**, **The Rust Book**), pencarian **Open Textbook Library API**, dan pencarian teks penuh **SQLite FTS5** lintas dokumen.
  - **Verifikasi:** Lolos 15 unit test (termasuk allowlist URL & parser JSON) + cek visual Chrome DevTools.
- **[x] Phase 4 — Adapter #4 (Verified Coding Curriculum & Local Code Runner)**
  - Editor **CodeMirror 6** (*lazy-loaded*) + runner subprocess lokal (**Python 3.11**, **Node 22**, **Rust**) dengan timeout `5 detik`, temp dir terisolasi, `CREATE_NO_WINDOW`, dan batas output `64 KB`.
  - 4 lab pemula terverifikasi + importer Exercism `canonical-data.json`.
  - **Verifikasi:** Lolos 23 unit test termasuk kill *infinite loop* & lulus 3 lab referensi.
- **[x] Phase 5 — Adapter #3 (Kolibri Channel Bridge) + Adapter #5 (`.imscc`) + Mastery Map**
  - Pembaca channel SQLite/media lokal Kolibri (*read-only*) + importer paket **`.imscc`** (OpenLearn, Saylor Academy).
  - Halaman **Peta Penguasaan** berbasis stabilitas/retrievability FSRS-5 & hasil test coding.
  - **Verifikasi:** Lolos 26 unit test (Kolibri, `.imscc` Zip-Slip, Mastery aggregation) + cek visual.
- **[x] Phase 6 — AI Opsional (*Strict Grounding* + Approval Queue), Polish & Dokumentasi (`v0.2.0`)**
  - Integrasi opsional Ollama lokal (nonaktif default, khusus `localhost`/`127.0.0.1`) dengan validator substring `verbatim_quote` + tab **`Perlu Persetujuan`**.
  - Lengkapi `README.md`, `README.id.md`, `CHANGELOG.md` (`v0.2.0`), audit akhir, dan rebuild release standalone via `.\build.ps1`.

---

## 8. Keputusan Awal (Final)

1. **Lokasi Offline Library:** **`D:\HardcorezLearnData`** (dikonfirmasi; build artifact di `D:\cargo-target`).
2. **Domain & Materi Tier-1 Prioritas:** **Cyber Security** lebih dulu (NIST CSF 2.0 / SP 800, OWASP, MITRE ATT&CK, CISA, MIT OCW 6.858, Boneh & Shoup), disusul **STEM** (OpenStax, CS50, The Rust Book, Python Docs, MDN, Kolibri) dan **Bahasa** (Japan Foundation *Irodori*).
3. **Frontend di Tauri 2:** **Preact + TypeScript + Vite (`pnpm`) + Pure Semantic CSS** (paling ringan & efisien).
4. **Bahasa Antarmuka App:** **English default**, dapat diganti ke **Bahasa Indonesia**.
5. **Disiplin Eksekusi:** Kunci **Phase 1 (Fondasi + FSRS-5)** sampai solid sebelum membuka adapter Phase 2–5.
