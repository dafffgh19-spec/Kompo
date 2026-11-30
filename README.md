# ♟️ KOMPO CHESS

Game catur lengkap berbasis **Rust** (tanpa dependensi eksternal) — seperti aplikasi catur di Play Store: bermain melawan AI, analisis akurasi per langkah, dan klasifikasi gerak ala chess.com (**Brilliant!!**, Great!, Best, Blunder??, dll).

## Fitur

- **Aturan catur lengkap**: rokade (ganjil & panjang), en passant, promosi pion, deteksi skak, skakmat, pat, aturan 50 langkah.
- **Engine AI**: negamax + alpha-beta pruning, quiescence search, move ordering (MVV-LVA), iterative deepening, piece-square tables, deteksi fase endgame, bonus pasangan bishop.
- **Analisis akurasi** ala chess.com: akurasi per langkah & total per pemain (berbasis persentase peluang menang / win%).
- **Klasifikasi gerak**: `Brilliant!!` (pengorbanan yang tetap terbaik), `Great!` (satu-satunya langkah baik), `Best`, `Excellent`, `Good`, `Inaccuracy?!`, `Mistake?`, `Blunder??`.
- **Mode analisis game**: analisis ulang daftar langkah dan dapatkan laporan lengkap.
- **Perintah interaktif**: `hint` (saran AI), `eval`, `legal`, `undo`, `fen`, `resign`.
- **Perft** bawaan untuk validasi kebenaran generator langkah.

## Cara Menjalankan

Butuh Rust (https://rustup.rs).

```bash
cargo build --release
```

### Main lawan AI

```bash
cargo run --release                 # kamu putih, AI depth 4
cargo run --release -- --color black
cargo run --release -- --depth 5
cargo run --release -- --fen "rnbqkbnr/... w KQkq - 0 1"
```

Selama bermain, ketik langkah dengan format UCI (`e2e4`, `e7e8q`) atau perintah: `help`, `legal`, `hint`, `eval`, `fen`, `undo`, `resign`, `quit`.

Setelah game selesai (skakmat / pat / menyerah), kamu akan ditanya apakah ingin menjalankan **analisis akurasi** untuk seluruh partai.

### Analisis sebuah partai

```bash
cargo run --release -- --analyze "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6"
cargo run --release -- --analyze "..." --fen "<FEN>"
```

Contoh keluaran:

```
No   Warna  Langkah      Penilaian          Loss  Akurasi
--------------------------------------------------
1    Putih  e4           Best               12cp    96.9%
2    Hitam  e5           Excellent          25cp    93.4%
...
Akurasi  Putih: 91.2%   |   Hitam: 88.7%
Putih: Brilliant=1 Great=2 Best=18 ...
```

### Uji kebenaran mesin (perft)

```bash
cargo run --release -- --perft 4
```

## 📱 Versi Android (APK)

Tersedia aplikasi Android (GUI papan catur sentuh, engine Rust via JNI):

- Project Android ada di `android-app/` (Kotlin, tanpa dependensi eksternal), jembatan JNI di `android-jni/`.
- APK di-build otomatis oleh GitHub Actions (`.github/workflows/android.yml`) pada setiap push:
  1. Buka tab **Actions** → pilih workflow **Build Android APK** → run terbaru
  2. Unduh artifact **kompo-chess-apk** (berisi `app-debug.apk` & `app-release-unsigned.apk`)
  3. Salin APK ke HP Android, aktifkan "Install unknown apps", lalu install
- Fitur aplikasi: ketuk bidak → ketuk kotak tujuan (promosi otomatis ratu), tombol **Baru/Undo/Analisis**, tingkat kesulitan AI (Mudah–Master), dan laporan akurasi + klasifikasi gerak dalam dialog.

Build manual (butuh Android SDK/NDK + Rust target android):

```bash
cargo install cargo-ndk
cd android-jni
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64-linux-android -o ../android-app/app/src/main/jniLibs build --release
cd ../android-app && gradle assembleDebug
```

## Menjalankan Test

```bash
cargo test --release
```

Mencakup: perft (posisi standar + Kiwipete), rokade, en passant, promosi, skakmat, pat, pencarian mate-in-1 oleh engine, ambang klasifikasi, dan rumus akurasi.

## Struktur Kode

| Berkas | Isi |
|---|---|
| `src/types.rs` | Tipe dasar: bidak, warna, langkah, koordinat |
| `src/board.rs` | Representasi papan, FEN, generator langkah legal, make/unmake, perft |
| `src/engine.rs` | Evaluasi (material + piece-square tables) dan pencarian (negamax, alpha-beta, quiescence, iterative deepening) |
| `src/analysis.rs` | SAN, klasifikasi gerak, rumus akurasi, laporan analisis game |
| `src/game.rs` | Alur permainan interaktif vs AI |
| `src/ui.rs` | Tampilan papan terminal & laporan |
| `src/main.rs` | CLI: `--color`, `--depth`, `--fen`, `--analyze`, `--perft` |

## Penilaian Gerak (ala chess.com)

- **Akurasi per langkah**: dihitung dari penurunan persentase peluang menang (`win%`) sebelum dan sesudah langkah, memakai formula `103.1668 * exp(-0.04354 * drop) - 3.1669`.
- **Brilliant!!**: langkah terbaik yang juga merupakan pengorbanan material (bidak dipertaruhkan) namun tetap unggul secara evaluasi.
- **Great!**: satu-satunya langkah yang mempertahankan keunggulan (langkah lain jauh lebih buruk).
- **Blunder??**: kehilangan ≥ 3 pion nilai evaluasi dibanding langkah terbaik.

Semakin tinggi `--depth` (dan build `--release`), semakin akurat penilaiannya.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
