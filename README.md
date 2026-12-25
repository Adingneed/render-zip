# Studio Render GitHub Actions (Gratis)

Render video Remotion + Three.js di mesin GitHub, paralel per chunk,
tanpa Colab, tanpa laptop/PC nyala. Alurnya semirip mungkin dengan
"upload zip → pencet render → unduh MP4":

1. Upload zip project ke folder `inbox/` — **render otomatis jalan sendiri**
   (trigger push), konfigurasinya dibaca dari `render-config.json`
2. Atau manual: pencet **Actions → Render Video → Run workflow**
3. Unduh MP4 dari **Artifacts**

`render-config.json` di root repo menentukan render otomatis:

```json
{"composition_id": "Demo", "total_frames": 90, "chunks": 8, "zip_path": "inbox/project.zip"}
```

Ganti isinya sesuai project kamu (`total_frames` = durasi detik × fps),
commit, lalu upload zip-nya ke `inbox/` — render langsung terpicu.
Input di tombol manual mengalahkan isi config bila diisi.

> GitHub Actions memang tidak punya tombol upload file di form Run workflow,
> jadi zip-nya di-upload dulu ke repo lewat web GitHub (bisa dari HP),
> baru tombol render dipencet. Itu batas platformnya, bukan pilihan desain.

## ⚠️ Repo PUBLIK = gratis tanpa batas, tapi isi terlihat semua orang

Jalur utama studio ini adalah **repo publik**: menit GitHub Actions gratis
tanpa batas untuk runner standar. Konsekuensinya serius:

- **JANGAN PERNAH upload secret apa pun di dalam zip**: `.env`, API key,
  token, password, file `.pem`, kunci SSH. Siapa saja di internet bisa
  mengunduh dan membacanya.
- Workflow punya scan pengaman: zip yang berisi file/pola secret akan
  **digagalkan sebelum diekstrak dan dijalankan**. Tapi scan itu jaring
  pengaman terakhir, bukan izin untuk ceroboh — file yang sudah ter-upload
  ke repo publik sudah terlanjur terlihat walau render-nya gagal.
- Kalau secret terlanjur ter-upload: anggap bocor, segera ganti/revoke
  key-nya di layanan asal.
- Project, aset, dan kode di zip juga terlihat publik. Kalau itu masalah,
  pakai repo privat (gratis 2.000 menit/bulan, tiap mesin chunk dihitung
  sendiri: 8 mesin × 5 menit = 40 menit kuota).

## Langkah dari HP (sekali setup)

1. Buat akun GitHub, lalu buat repo baru: **New repository**, nama bebas
   (misal `studio-render`), pilih **Public**, centang *Add a README file*.
2. Upload isi folder studio ini ke repo: buka repo → **Add file → Upload files**
   → pilih semua file/folder studio ini (termasuk folder `.github`) → **Commit changes**.
   - Kalau upload folder dari HP susah, upload file satu per satu mengikuti
     struktur foldernya. File terpenting: `.github/workflows/render.yml`
     dan folder `scripts/`.
3. Buka tab **Actions**. Kalau muncul tombol *I understand my workflows,
   enable them*, pencet itu.

## Render video (tiap kali)

1. Siapkan zip project Remotion kamu. Isi zip: root project berisi
   `package.json` (boleh di dalam satu subfolder). **Jangan ikutkan**
   `node_modules/` (bikin zip raksasa, akan di-install ulang di runner)
   dan jangan ikutkan secret apa pun.
2. Di repo: buka folder `inbox/` → **Add file → Upload files** → pilih zip
   kamu, beri nama `project.zip` → **Commit changes**.
   - Alternatif: zip ditaruh di link publik langsung (misal file hosting),
     lalu isi input `zip_url` saat Run workflow, langkah upload dilewati.
3. Tab **Actions** → **Render Video** → **Run workflow**, isi:
   - `composition_id`: ID composition di project kamu (demo: `Demo`)
   - `total_frames`: total frame = durasi detik × fps.
     Contoh: 60 detik × 30 fps = `1800`. Demo: `90`.
     Cara tahu pasti: lihat `durationInFrames` di file Root project kamu.
   - `chunks`: jumlah mesin paralel, `8` seimbang (maks 20).
   - `zip_path`: biarkan `inbox/project.zip` kecuali nama file beda.
   - `props_json`: opsional, props untuk composition.
4. Pencet **Run workflow** (tombol hijau). Render jalan: job *prepare*
   memvalidasi + scan secret + membagi frame, job *render* jalan paralel
   per chunk, job *merge* menggabung jadi satu MP4.
5. Selesai: buka run yang hijau → bagian **Artifacts** → unduh
   **video-final**. Isinya `final.mp4`.

## Tes dulu pakai demo

Folder `demo/` berisi project Remotion minimal (composition `Demo`,
90 frame, 1080×1920, 30 fps), dan `inbox/project.zip` sudah berisi zip
demo itu. Jadi setelah setup, langsung Run workflow dengan nilai default
untuk membuktikan tombolnya jalan sebelum memakai project sendiri.

## Cara kerja & batas jujur

- Tiap chunk dirender di runner Ubuntu terpisah:
  `npx remotion render <comp> chunk-N.mp4 --frames=start-end`,
  lalu digabung ffmpeg concat (stream copy, fallback re-encode).
- Runner gratis itu CPU saja, **tanpa GPU**: Three.js jalan lewat
  SwiftShader (software). Kecepatannya datang dari paralel chunk,
  bukan GPU. Scene berat tetap bisa lama per chunk; naikkan `chunks`
  bila perlu.
- Batas: 1 job maks 6 jam, artifact final disimpan 14 hari,
  chunk 7 hari. Unduh hasilmu, jangan jadikan artifact arsip permanen.
- Repo publik: menit gratis tanpa batas saat ini; kebijakan GitHub
  bisa berubah. Repo privat: 2.000 menit/bulan di plan gratis.
- Lisensi Remotion: gratis untuk individu dan tim kecil; perusahaan
  4+ orang butuh lisensi Remotion. Cek remotion.dev/license.

## Struktur

```
.github/workflows/render.yml   workflow render (push otomatis + tombol manual)
render-config.json             konfigurasi render otomatis jalur push
scripts/read-config.mjs        baca config + override input manual
scripts/plan-chunks.mjs        hitung rentang frame per chunk (+ test)
scripts/scan-secrets.mjs       scan secret di zip, gagalkan render bila ketemu
scripts/prepare-project.mjs    unzip aman anti zip-slip, cari package.json
scripts/merge-chunks.sh        gabung chunk + verifikasi ffprobe
scripts/make-demo-zip.sh       buat ulang inbox/project.zip dari demo/
demo/                          project Remotion contoh
inbox/project.zip              zip demo siap render (ganti dengan project kamu)
```
