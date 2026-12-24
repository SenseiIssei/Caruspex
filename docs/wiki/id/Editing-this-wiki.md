<!-- en: c79a2a32 -->
# Mengedit wiki ini

Wiki ini dibuat dari folder [docs/wiki](../wiki) di repositori. **Jangan mengeditnya lewat antarmuka web**: pembaruan
berikutnya akan menimpanya. Buka saja pull request, atau [beri tahu saya](Reporting-a-problem.md) apa yang salah.

## Cara sebuah halaman ditulis

- Nama berkas adalah judulnya: `Health-check.md` menjadi "Health check". Baris pertama mengulanginya sebagai heading.
- Tautannya relatif: `Glossary.md#adapters` untuk halaman, `../ARCHITECTURE.md` untuk dokumen, `../screenshot-live.png` untuk
  gambar.
- Angka yang sudah ada di tempat lain tidak diketik ulang. Placeholder dalam kurung kurawal ganda mengambilnya dari sumber, lihat `FACTS`
  di [tools/wiki.py](../../tools/wiki.py).
- Setiap halaman tercantum di `_Sidebar.md`.
- Gambarkan versi yang sudah diterbitkan, hanya yang benar, dan sebutkan apa yang belum diuji.

## Bahasa lain

Tiap bahasa punya folder dengan nama berkas yang sama, misalnya `docs/wiki/de/Health-check.md`. Halamannya memiliki heading
yang sama dalam urutan yang sama, dan tautannya persis seperti di halaman bahasa Inggris, termasuk anchor-nya. Baris pertama memuat
sidik jari (fingerprint) halaman bahasa Inggris yang diterjemahkan:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Kalau halaman bahasa Inggrisnya berubah nanti, terjemahannya mendapat catatan di bagian atas sampai ada yang memperbaruinya.

## Memeriksa

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

Perintah pertama menemukan tautan mati, halaman yang hilang, dan nama yang salah. Yang kedua menulis halaman jadinya untuk dilihat. Setelah
digabung, workflow [wiki.yml](../../.github/workflows/wiki.yml) menyalinnya ke sini.
