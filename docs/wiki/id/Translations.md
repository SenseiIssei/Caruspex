<!-- en: 0da638ac -->
# Terjemahan

Caruspex tersedia dalam 20 bahasa: Arab, Ibrani, Mandarin (aksara sederhana dan tradisional), Ceko, Belanda, Inggris, Prancis, Jerman, Hindi, Indonesia, Italia, Jepang,
Korea, Polandia, Portugis, Rusia, Spanyol, Turki, dan Ukraina. Kalau ada teks yang terdengar aneh dalam bahasamu, tolong beri tahu saya. Kamu tidak
harus jadi pengembang.

## Memperbaiki sebuah teks

1. Temukan di `translations/<code>/`. Aslinya dalam bahasa Inggris dengan id yang sama ada di `translations/source/`.
2. Teks antarmuka yang lebih baru ada di `app/src/i18n/new-texts/`, semua bahasa dari satu teks berada bersama.
3. Ubah hanya teksnya, bukan id-nya, lalu buka pull request. Atau [buka issue](Reporting-a-problem.md) berisi teks lama dan
   teks yang lebih baik.

Aksara Mandarin tradisional tidak punya folder: teksnya dibuat saat build dari teks sederhana dengan pasangan kata di
`translations/zh-Hant.txt`. Kalau ada kata yang salah, perbaiki pasangannya di sana.

## Aturan

- Pertahankan placeholder seperti `%1` dan `%n`, pergantian baris, kode kesalahan, dan nama seperti OBD, ELM327, atau UDS.
- Pakai kata yang akan dipakai mekanik di negaramu, sederhana dan ramah.
- Tanpa tanda pisah panjang. Pakai koma, titik dua, atau tanda hubung biasa.

Panduan lengkapnya adalah [TRANSLATING.md](../../translations/TRANSLATING.md).

## Untuk pengembang

Bahasa Jerman dan Inggris ditulis langsung di kode, `l("German", "English")` dalam Rust. Teks bahasa Inggris adalah kuncinya, jadi mengubahnya akan menggugurkan
terjemahannya.

```bash
python tools/i18n_rust.py              # teks mana yang belum ada
python tools/i18n_rust.py --strict     # gagal selama ada bahasa yang masih kekurangan teks
```

## Situs web dan wiki

Situs web ada di `docs/site/content/<code>/`, wiki ini di `docs/wiki/<code>/`, lihat
[Mengedit wiki ini](Editing-this-wiki.md). Bahasa baru menyentuh banyak tempat, jadi tolong buka issue dulu.
