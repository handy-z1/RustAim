<div align="center">

<p><a href="README.md">English</a> · <b>Bahasa Indonesia</b> · <a href="README.ja.md">日本語</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.th.md">ไทย</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-on-dark.svg">
  <img src="docs/assets/logo-on-light.svg" alt="RustAim" width="340">
</picture>

<h3>Overlay crosshair yang kamu gambar sendiri.</h3>

<p>Gambar piksel demi piksel, susun dari layer, atau pakai gambar apa saja. Ditulis dengan Rust, hanya makan sekitar 16 MB memori saat main,<br>tanpa akun, iklan, atau fitur berbayar.</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/badge/download-latest-FF5A1F?style=for-the-badge" alt="Unduh rilis terbaru"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-000000?style=for-the-badge" alt="Windows 10 dan 11">
  <img src="https://img.shields.io/badge/price-free%20forever-000000?style=for-the-badge" alt="Gratis selamanya, tanpa versi berbayar">
</p>
<p>
  <img src="https://img.shields.io/badge/made%20with-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Dibuat dengan Rust">
  <img src="https://img.shields.io/badge/UI-GPUI-000000?style=flat-square" alt="Antarmuka dibuat dengan GPUI">
  <img src="https://img.shields.io/badge/no-Electron%20%C2%B7%20telemetry%20%C2%B7%20account-000000?style=flat-square" alt="Tanpa Electron, tanpa telemetri, tanpa akun">
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-000000?style=flat-square" alt="Lisensi: MIT atau Apache-2.0"></a>
</p>
<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><img src="https://img.shields.io/github/v/release/handy-z1/RustAim?style=flat-square&color=000000&label=version" alt="Versi terbaru"></a>
  <a href="https://github.com/handy-z1/RustAim/releases"><img src="https://img.shields.io/github/downloads/handy-z1/RustAim/total?style=flat-square&color=000000" alt="Jumlah unduhan"></a>
  <a href="https://github.com/handy-z1/RustAim/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/handy-z1/RustAim/ci.yml?branch=main&style=flat-square&label=build" alt="Status build"></a>
  <a href="https://github.com/handy-z1/RustAim/stargazers"><img src="https://img.shields.io/github/stars/handy-z1/RustAim?style=flat-square&color=000000" alt="Jumlah bintang"></a>
</p>

<p>
  <a href="https://github.com/handy-z1/RustAim/releases/latest"><b>Unduh</b></a> ·
  <a href="#quick-start">Mulai cepat</a> ·
  <a href="#features">Fitur</a> ·
  <a href="#anti-cheat">Anti-cheat</a> ·
  <a href="#troubleshooting">Mengatasi masalah</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#keyboard-shortcuts">Pintasan</a> ·
  <a href="#config-file">Konfigurasi</a> ·
  <a href="CHANGELOG.md">Catatan perubahan</a>
</p>

<p align="center">
  <b>RustAim — Overlay Crosshair Gratis untuk Windows</b>
</p>

https://github.com/user-attachments/assets/36619864-6da1-434f-a55a-c218b66e3fdd

<img src="docs/screenshots/editor.png" alt="Editor RustAim, dengan preset di kiri, crosshair piksel di atas grid yang diperbesar di tengah, dan pratinjau dalam ukuran asli di kanan" width="100%">

<sub>Menggambar crosshair piksel demi piksel. Kolom kanan menampilkannya dalam ukuran asli di atas enam latar.</sub>

<img src="docs/screenshots/drawing.gif" alt="Crosshair digambar piksel demi piksel di RustAim, dengan pencerminan dan garis tepi, serta crosshair aslinya diperbesar di sudut" width="420">

</div>

<a id="why-rustaim"></a>
## Kenapa RustAim

<p align="center"><b>16 MB</b> memori saat main · <b>0,001%</b> dari satu core CPU · <b>satu exe 12,8 MB</b> · <b>51</b> crosshair siap pakai</p>

<table>
<tr>
<td width="33%" valign="top"><b>Gratis selamanya</b><br>Semua fitur gratis. Tidak ada versi "Pro", tidak ada masa uji coba, tidak ada preset yang dikunci, dan tidak ada iklan.</td>
<td width="33%" valign="top"><b>Tetap di PC kamu</b><br>Tidak ada server, sinkronisasi cloud, akun, atau telemetri. Tidak ada data tentang kamu yang keluar dari komputermu.</td>
<td width="33%" valign="top"><b>Ringan</b><br>Hanya menggambar ulang saat ada yang berubah, jadi hampir tidak memakai apa-apa saat kamu main (<a href="docs/PERF.md">hasil pengukuran</a>).</td>
</tr>
<tr>
<td width="33%" valign="top"><b>Tidak menyentuh game</b><br>Jendela terpisah di atas game. RustAim tidak pernah menyentuh game itu sendiri (<a href="#anti-cheat">apa saja yang tidak pernah dilakukannya</a>).</td>
<td width="33%" valign="top"><b>Gambar apa saja</b><br>Editor piksel, layer berisi garis, lingkaran, dan bentuk, atau gambar apa pun. Tempel kode Valorant atau CS2 untuk mulai dari crosshair yang kamu pakai di game.</td>
<td width="33%" valign="top"><b>Terbuka dan milikmu</b><br>MIT atau Apache-2.0. Semua pengaturanmu ada di satu file <code>config.toml</code> biasa yang bisa dicadangkan, dibagikan, atau diedit manual.</td>
</tr>
</table>

<a id="get-rustaim"></a>
## Dapatkan RustAim

1. Unduh `RustAim-setup-x.y.z.exe` dari [rilis terbaru](https://github.com/handy-z1/RustAim/releases/latest).
2. Jalankan. RustAim akan terpasang untuk akunmu saja, tanpa hak administrator, dan muncul di menu Start. Tidak perlu memasang runtime apa pun.
3. Editor terbuka saat pertama kali dijalankan. Setelah itu, klik ikon di tray atau jalankan RustAim lagi.

Untuk update, jalankan installer versi yang lebih baru. Installer akan menutup RustAim lebih dulu, dan preset kamu tetap aman.

> [!NOTE]
> Installer-nya belum ditandatangani secara digital (code-signed), jadi Windows SmartScreen mungkin memberi peringatan saat pertama kali. Klik **More info** (Info selengkapnya), lalu **Run anyway** (Tetap jalankan). Untuk memeriksa unduhanmu lebih dulu, lihat [Mengatasi masalah](#troubleshooting).

> [!IMPORTANT]
> RustAim tidak pernah melakukan hook ke dalam game, jadi tidak bisa tampil di atas game yang berjalan dalam mode layar penuh *exclusive*. Pakai mode **borderless** atau **windowed fullscreen**.

<a id="quick-start"></a>
## Mulai cepat

1. Klik ikon RustAim di area notifikasi taskbar untuk membuka editor. Ikonnya mungkin tersembunyi di balik panah **^**.
2. Klik sebuah preset di daftar sebelah kiri, atau klik **+** untuk mulai dari salah satu dari 51 crosshair siap pakai atau menggambar sendiri. Crosshair di layarmu berubah selagi kamu mengedit, dan RustAim menyimpannya otomatis.
3. Di pengaturan video game, ubah mode tampilan ke **Borderless** atau **Windowed fullscreen**.
4. Jalankan game. Tekan **Ctrl+Alt+F9** untuk menampilkan atau menyembunyikan crosshair.

<a id="features"></a>
## Fitur

**Buat crosshair**
- **Gambar piksel demi piksel:** pensil, penghapus, garis, persegi panjang, elips, isi warna, pengambil warna, dan mode cermin.
- **Pakai gambar:** pilih file PNG, JPG, GIF, WebP, atau BMP, seret ke editor, atau tempel. RustAim bisa memiringkannya, menghapus latarnya, mewarnainya, atau mengubahnya jadi piksel yang bisa kamu edit lagi.
- **Susun dari layer:** 1 sampai 12 garis di sudut mana pun, garis luar, titik, lingkaran, outline, dan sembilan bentuk, dari segitiga dan chevron sampai bintang dan hati. Sebagian besar layer bisa punya warna sendiri.
- **Bikin bergerak:** berputar, berdenyut, memudar, atau berganti-ganti warna pelangi dengan kecepatan sesukamu, dan melebar saat kamu menembak.
- **Animasikan:** gambar frame demi frame, atau pilih GIF, WebP animasi, atau PNG animasi dan langsung diputar di layarmu.
- **Bawa crosshair dari game:** tekan Ctrl+V di mana saja dalam editor untuk mengimpor kode crosshair Valorant atau CS2.
- **Bagikan:** salin crosshair mana pun sebagai kode RustAim pendek yang bisa ditempel orang lain, atau simpan sebagai PNG transparan.
- **Bawa ke game:** salin sebagai kode crosshair Valorant atau CS2. RustAim memberi tahu bagian yang tidak bisa ditampilkan game, misalnya lingkaran.
- **Perbaiki kode CS2 lama:** CS2 menolak kode yang diawali `CSGO-`. RustAim mengubahnya jadi kode yang diterima CS2.
- **Mulai dari crosshair siap pakai:** ada 51, termasuk logo RustAim, roda gigi Rust, dan seekor kepiting.

**Editor yang terasa seperti program grafis**
- Kanvas piksel dengan penggaris, grid, zoom, dan geser, daftar layer, serta properti layer yang dipilih.
- Klik sebuah layer di kanvas atau di daftar, lalu tarik handle putihnya atau ubah propertinya. Setiap perubahan langsung terlihat di crosshair yang asli.
- Seret sebuah angka, atau klik lalu ketik atau scroll. Ctrl dan roda mouse bisa mengubah angka mana pun. Tahan Shift untuk langkah yang lebih besar, atau Alt sambil menyeret untuk langkah yang lebih kecil. Klik dua kali untuk kembali ke nilai default.
- Crosshair dalam ukuran aslinya di atas enam latar, dari hitam sampai rumput dan langit.
- Undo dan redo untuk semua yang kamu lakukan pada preset, serta posisi tengah yang pas sampai ke piksel dengan geser 1px.
- Perbesar crosshair mana pun 2x, 3x, atau 4x, piksel demi piksel, supaya tampilannya tetap sama di monitor 1440p atau 4K.

**Saat kamu main**
- **Crosshair untuk tiap game:** pilih preset untuk sebuah game, dan RustAim akan berganti saat game itu muncul di depan. Crosshair juga bisa disembunyikan di tempat lain.
- **Posisi untuk tiap game:** geser crosshair untuk game yang titik bidiknya bukan di tengah layar.
- **Saat membidik:** sembunyikan crosshair, tampilkan hanya saat itu, atau ganti ke preset lain. Bisa dengan tombol kanan, tengah, atau samping mouse, ditahan atau ditekan sekali (mati secara default).
- **Hilang di menu:** crosshair bisa sembunyi saat game menampilkan pointer mouse, misalnya di menu, peta, atau inventori (mati secara default).
- **Sampai 100 preset:** masing-masing bergambar, bisa kamu seret ke urutan mana pun, dan diganti lewat ikon tray atau hotkey global: berikutnya, sebelumnya, atau satu hotkey untuk tiap preset.
- **Monitor mana pun:** monitor utama, monitor tertentu, atau monitor tempat jendela aktif berada.
- **Kembali sendiri:** setelah sleep, saat monitor dicabut atau dipasang, dan saat game kembali menaruh dirinya di posisi paling atas.
- **Ikut menyala bersama Windows:** kalau kamu menyalakannya (mati secara default).
- **Untuk streamer:** RustAim bisa menyimpan gambar transparan crosshair untuk OBS, supaya penontonmu juga melihatnya (mati secara default).

<a id="anti-cheat"></a>
## Anti-cheat

RustAim adalah program terpisah yang menggambar jendela transparan dan tembus klik di atas layarmu. RustAim tidak pernah menyentuh game itu sendiri.

| RustAim tidak pernah | Artinya |
|---|---|
| Menyuntikkan kode ke game | Tanpa DLL, tanpa hook ke DirectX atau Vulkan |
| Membaca atau menulis memori game | Tidak pernah membuka proses game |
| Mengirim input | Tidak ada tombol atau klik tiruan |
| Melihat layarmu | Tidak ada tangkapan layar dalam bentuk apa pun |
| Memakai driver kernel | Berjalan sebagai aplikasi biasa |

Yang dipakainya hanyalah fitur Windows biasa yang bisa dipakai aplikasi desktop mana pun:

- **Hotkey** lewat `RegisterHotKey` bawaan Windows, bukan keyboard hook.
- **Game yang sedang di depan** dari event jendela (`SetWinEventHook`, out of context, jadi tidak ada yang dimuat ke program lain), dan namanya dari daftar program yang berjalan di Windows, sama seperti Task Manager.
- **Tombol mouse** dari Raw Input Windows, yang hanya bisa mendengarkan. RustAim hanya memintanya kalau ada opsi yang membutuhkannya, misalnya apa yang terjadi saat kamu membidik, atau crosshair yang melebar saat menembak.
- **Apakah pointer mouse sedang tampil**, untuk menyembunyikan crosshair di menu game, dari event jendela yang sama dengan yang dipakai pembaca layar. Hanya saat opsi itu dinyalakan.

> [!WARNING]
> Tidak ada aplikasi overlay yang bisa menjamin semua game mengizinkannya. Anti-cheat mencari program yang mengubah atau membaca game, dan RustAim tidak melakukan keduanya. Tapi setiap game, liga, dan turnamen punya aturan sendiri soal overlay crosshair. Cek aturannya sebelum kamu memakai RustAim di ranked, liga, atau turnamen.

<a id="troubleshooting"></a>
## Mengatasi masalah

<details>
<summary><b>Windows SmartScreen atau antivirus memberi peringatan soal RustAim. Apakah aman?</b></summary>

RustAim belum ditandatangani secara digital, dan Windows sering memberi peringatan untuk program baru yang belum banyak diunduh orang. Di SmartScreen, klik **More info** (Info selengkapnya), lalu **Run anyway** (Tetap jalankan).

Untuk memastikan file yang kamu punya memang hasil build GitHub, jalankan perintah ini di PowerShell, di folder tempat kamu mengunduhnya. Bandingkan hasilnya dengan SHA-256 di bagian **Download** pada catatan rilis:

```powershell
(Get-FileHash .\RustAim-setup-*.exe).Hash
```

Kalau kamu punya [GitHub CLI](https://cli.github.com), kamu juga bisa memeriksa bahwa GitHub membuat installer itu dari repositori ini. Cara ini berlaku untuk rilis mulai v0.6. Pakai nama file unduhanmu:

```powershell
gh attestation verify .\RustAim-setup-x.y.z.exe --repo handy-z1/RustAim
```

Kalau antivirus masih menandainya, tolong [buka issue](https://github.com/handy-z1/RustAim/issues/new/choose) dengan menyebut nama antivirusnya, supaya kami bisa melaporkannya sebagai false positive. Kamu juga bisa [build RustAim sendiri](#build-it-yourself).

</details>

<details>
<summary><b>Crosshair tidak muncul di game.</b></summary>

- Atur game ke mode **borderless** atau **windowed fullscreen**. RustAim tidak bisa tampil di atas layar penuh exclusive ([alasannya](#get-rustaim)).
- Tekan **Ctrl+Alt+F9**. Tombol ini menampilkan dan menyembunyikan crosshair, jadi mungkin kamu tidak sengaja menyembunyikannya.
- Kalau **Only in these games** (hanya di game ini) menyala, game-nya harus ada di daftar Games di Settings.
- Kalau kamu punya lebih dari satu monitor, atur **Monitor** di halaman Settings ke monitor tempat game berjalan.

</details>

<details>
<summary><b>Crosshair tidak bereaksi saat aku membidik atau menembak di game.</b></summary>

Kalau game berjalan sebagai administrator, Windows tidak meneruskan tombol mouse-nya ke program yang tidak berjalan sebagai administrator. Dalam hal ini, RustAim juga perlu dijalankan sebagai administrator. Lakukan itu hanya kalau memang perlu: program dengan hak administrator bisa menimbulkan kerusakan lebih besar kalau ada yang salah. Caranya, klik kanan RustAim di menu Start lalu pilih **Run as administrator**.

</details>

<a id="faq"></a>
## FAQ

<details>
<summary><b>Apakah game jadi lebih lambat?</b></summary>

Tidak lebih dari aplikasi kecil mana pun. Saat kamu main, RustAim memakai 0,001% dari satu core CPU atau kurang, karena hanya menggambar ulang saat ada yang berubah. Lihat [Performa](#performance).

</details>

<details>
<summary><b>Bagaimana cara membagikan crosshair, atau memakai milik orang lain?</b></summary>

Pilih crosshair-nya lalu tekan **Ctrl+C** di editor. Itu menyalin kode `RustAim:` yang pendek. Siapa pun yang menerimanya tinggal menekan **Ctrl+V** di editor mereka. Kode Valorant dan CS2 ditempel dengan cara yang sama. [Galeri crosshair](crosshairs/README.md) berisi kode dari pemain lain.

</details>

<details>
<summary><b>Bagaimana cara uninstall RustAim?</b></summary>

1. Buka **Settings > Apps > Installed apps** di Windows (di Windows 10, **Apps & features**), cari RustAim, lalu pilih **Uninstall**. Ini akan menutup RustAim dan mematikan **Start with Windows** (ikut menyala bersama Windows) untukmu.
2. Preset kamu tetap disimpan, siapa tahu kamu kembali. Untuk menghapusnya juga, hapus folder `%APPDATA%\RustAim`.

</details>

<a id="keyboard-shortcuts"></a>
## Pintasan keyboard

Pintasan editor berlaku saat editor ada di depan. Hotkey berlaku di mana saja, termasuk di dalam game, dan bisa kamu ubah di halaman Settings.

<details>
<summary><b>Semua pintasan</b></summary>

| Di editor | |
|---|---|
| Roda mouse, + (atau =) dan - | Zoom |
| Seret di tempat kosong, atau tombol tengah | Geser kanvas |
| F, G | Paskan tampilan ke crosshair, tampilkan atau sembunyikan grid |
| Ctrl+Z, Ctrl+Y atau Ctrl+Shift+Z | Undo, redo |
| Ctrl+1 sampai Ctrl+9 | Pilih preset |
| Ctrl+D, Ctrl+Del | Duplikat atau hapus preset |
| Ctrl+C | Salin crosshair sebagai kode RustAim |
| Ctrl+V | Impor kode RustAim, Valorant, atau CS2, atau pakai gambar yang disalin |
| V, P, E | Pilih, pensil, penghapus |
| L, R, O | Garis, persegi panjang, elips. Tahan Shift untuk mengunci garis ke horizontal, vertikal, atau 45°, membuat persegi, atau membuat lingkaran. |
| B, I | Isi area, ambil warna |
| Tombol kanan mouse | Menghapus saat alat gambar dipilih |
| Esc | Kembali ke mode pilih |
| Atas, Bawah di sebuah angka | Ubah nilainya, per 10 dengan Shift |
| Enter, Esc di sebuah angka | Simpan atau batalkan yang kamu ketik |

| Hotkey default | |
|---|---|
| Ctrl+Alt+F9 | Tampilkan atau sembunyikan crosshair |
| Ctrl+Alt+Right, Ctrl+Alt+Left | Preset berikutnya, sebelumnya |

</details>

<a id="config-file"></a>
## File konfigurasi

<details>
<summary><b>Semua pengaturan di <code>config.toml</code></b></summary>

Editor menyimpan ke `%APPDATA%\RustAim\config.toml`. Kamu juga bisa mengeditnya manual: begitu disimpan, crosshair langsung diperbarui, dan RustAim tetap menyimpan komentarmu. Apa pun yang tidak kamu tulis memakai nilai default:

```toml
monitor = "primary"
only_in_games = true

[hotkeys]
toggle = "Ctrl+Alt+F9"

[[games]]
exe = "cs2.exe"
name = "Counter-Strike 2"
preset = 0

[[presets]]
name = "Classic"
color = "#00FF00"

[presets.lines]
length = 8
thickness = 2
gap = 4
```

Untuk memakai file konfigurasi lain, jalankan RustAim dengan `--config`. Setiap file konfigurasi berjalan sebagai RustAim tersendiri, jadi ini tetap bisa dipakai saat RustAim sudah berjalan dengan file yang biasa kamu pakai:

```powershell
& "$env:LOCALAPPDATA\Programs\RustAim\RustAim.exe" --config D:\crosshairs\event.toml
```

Kesalahan di file tidak akan menghilangkan preset kamu. RustAim memberi tahu apa yang salah, tetap berjalan dengan bagian yang bisa dibaca, dan menyimpan salinan seperti `config.toml.bak` sebelum menimpa file yang berisi kesalahan. Masalah juga ditulis ke `rustaim.log`, di sebelah file konfigurasi. File log itu tetap ada di komputermu.

Nomor preset dihitung dari 0, jadi preset pertama adalah `0`, yaitu yang dipilih **Ctrl+1**. Nomor monitor dihitung dari 1, dari kiri ke kanan.

| Pengaturan | Default | Keterangan |
|---|---|---|
| `active` | `0` | Nomor preset yang sedang dipakai |
| `monitor` | `"primary"` | `"primary"`, `"follow-foreground"`, atau nomor monitor |
| `only_in_games` | `false` | Sembunyikan crosshair di luar `games` yang terdaftar |
| `hide_with_pointer` | `false` | Sembunyikan crosshair saat pointer mouse tampil, misalnya di menu game |
| `stream_picture` | `false` | Simpan `crosshair-for-obs.png`, gambar crosshair untuk OBS, di sebelah file config |
| `aiming.action` | `"nothing"` | Saat membidik: `"hide"`, `"show"` (hanya saat itu), atau `"switch"` ke `aiming.preset` |
| `aiming.button`, `.toggle` | `"right"`, `false` | Juga `"middle"`, `"back"`, dan `"forward"`. `toggle` berarti tekan sekali, bukan ditahan |
| `aiming.preset` | `"active"` | `"active"` atau nomor preset |
| `hotkeys.toggle`, `.next_preset`, `.prev_preset` | `"Ctrl+Alt+F9"`, `"Ctrl+Alt+Right"`, `"Ctrl+Alt+Left"` | Sebuah hotkey, atau `""` untuk tidak ada |

Setiap entri `[[games]]` adalah satu game.

| Pengaturan | Default | Keterangan |
|---|---|---|
| `exe` | tidak ada | Nama file, misalnya `"cs2.exe"` |
| `name` | tidak ada | Nama yang ditampilkan di editor |
| `preset` | `"active"` | `"active"` atau nomor preset |
| `aiming` | `true` | Apakah `aiming` berlaku di game ini |
| `offset_x`, `offset_y` | `0` | Menggeser crosshair di game ini, ditambahkan ke posisi preset |

Setiap entri `[[presets]]` adalah satu crosshair. Ukuran dalam piksel fisik dan warna ditulis `"#RRGGBB"` atau `"#RRGGBBAA"`.

| Pengaturan | Default | Keterangan |
|---|---|---|
| `name` | `"Classic"` | |
| `hotkey` | `""` | Hotkey untuk beralih ke preset ini, misalnya `"Ctrl+Alt+1"` |
| `color`, `opacity` | `"#00FF00"`, `1.0` | Opacity dari 0.0 sampai 1.0 |
| `scale` | `1` | Menampilkan setiap piksel 1 sampai 4 kali lebih lebar dan tinggi |
| `offset_x`, `offset_y` | `0` | Jarak dari tengah monitor |
| `lines.length`, `.thickness`, `.gap` | `8`, `2`, `4` | |
| `lines.top`, `.bottom`, `.left`, `.right` | `true` | Matikan garis satu per satu |
| `lines.count`, `.rotation` | `4`, `0` | Sampai 12 garis yang tersebar rata, diputar dalam derajat |
| `outer.enabled`, `.length`, `.thickness`, `.gap` | `false`, `4`, `2`, `18` | Set garis kedua yang lebih jauh ke luar |
| `dot.enabled`, `.size` | `false`, `2` | |
| `outline.enabled`, `.thickness`, `.color` | `true`, `1`, `"#000000"` | |
| `circle.enabled`, `.radius`, `.thickness` | `false`, `12`, `2` | |
| `shape.enabled`, `.figure` | `false`, `"triangle"` | Juga `square`, `diamond`, `hexagon`, `star`, `heart`, `chevron`, `corners`, dan `arcs` |
| `shape.size`, `.thickness`, `.filled`, `.rotation` | `12`, `2`, `false`, `0` | |
| `outer.color`, `dot.color`, `circle.color`, `shape.color` | `"same"` | `"same"` seperti crosshair, atau sebuah warna |
| `image.enabled`, `.file`, `.size` | `false`, tidak ada, `48` | File di folder `images` di sebelah file konfigurasi, dan panjang sisi terpanjangnya |
| `image.rotation` | `0` | Memutar gambar dalam derajat |
| `image.recolor`, `.remove_background` | `false` | |
| `motion.kind` | `"none"` | `"spin"` dan `"pulse"` menggerakkan garis, `"fade"` dan `"rainbow"` mengubah warna |
| `motion.speed`, `.reach` | `30`, `6` | Siklus per menit, dan seberapa jauh denyutnya |
| `spread.enabled`, `.reach` | `false`, `8` | Merenggangkan garis selama tombol kiri mouse ditahan |
| `drawing` | kosong | `rows` berisi huruf, satu untuk tiap piksel. Setiap huruf mewakili salah satu `colors`. `left` dan `top` menentukan titik mulainya. |
| `animation.speed` | `8` | Jumlah frame per detik, 1 sampai 60 |
| `animation.frames` | kosong | Frame setelah `drawing`, ditulis dengan cara yang sama. Paling banyak 32 termasuk yang pertama. |

</details>

<a id="performance"></a>
## Performa

Diukur di Windows 11 pada 1920x1080 dengan crosshair tampil. Detailnya ada di [docs/PERF.md](docs/PERF.md).

| | Saat main | Editor terbuka |
|---|---|---|
| CPU, porsi dari satu core | 0,001% atau kurang | 1,7% |
| Memori (working set) | 15,7 MB | 57 MB |
| Thread | 7 | 37 |

RustAim adalah satu exe berukuran 12,8 MB. Crosshair-nya muncul sekitar 30 ms setelah dijalankan, atau 0,2 detik saat pertama kali.

<a id="build-it-yourself"></a>
## Build sendiri

Di Windows 10 atau 11 (x64), pasang [Rust](https://rustup.rs) versi stabil terbaru dan [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) dengan workload **Desktop development with C++**. Lalu jalankan:

```sh
git clone https://github.com/handy-z1/RustAim
cd RustAim
cargo build --release
```

Aplikasinya ada di `target\release\rustaim.exe`.

<a id="join-in"></a>
## Ikut berkontribusi

- **Bagikan crosshair-mu** di [galeri](crosshairs/README.md).
- **Menemukan bug atau ingin sesuatu?** [Buka issue](https://github.com/handy-z1/RustAim/issues/new/choose). [Roadmap](ROADMAP.md) menunjukkan apa yang sudah direncanakan.
- **Mau ikut membangunnya?** Mulai dari [CONTRIBUTING.md](CONTRIBUTING.md).
- **Menemukan masalah keamanan?** Tolong ikuti [SECURITY.md](SECURITY.md), jangan membuka issue.

Apa saja yang berubah di tiap versi ada di [catatan perubahan](CHANGELOG.md).

<a id="license"></a>
## Lisensi

Berlisensi di bawah [Apache License 2.0](LICENSE-APACHE) atau [MIT license](LICENSE-MIT), sesuai pilihanmu. Crate `crates/gamecodes` hanya MIT, karena berisi kode dari [csgo-sharecode](https://github.com/akiver/csgo-sharecode) ([NOTICE](crates/gamecodes/NOTICE)). Installer menaruh `THIRD-PARTY-NOTICES.txt` di samping `RustAim.exe`, berisi lisensi dari semua yang ada di dalam exe.

Crosshair siap pakai "Rust" adalah versi piksel dari logo Rust milik Rust Foundation, dipakai di bawah [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) sesuai [kebijakan merek dagang Rust](https://rustfoundation.org/policy/rust-trademark-policy/). RustAim tidak berafiliasi dengan, atau didukung oleh, Rust Project maupun Rust Foundation.

---

<sub>Dokumen ini diterjemahkan dari [README bahasa Inggris](README.md). Kalau ada perbedaan, versi bahasa Inggris yang berlaku.</sub>
