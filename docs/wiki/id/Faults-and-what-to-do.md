<!-- en: 018936df -->
# Kesalahan dan apa yang harus dilakukan

## Memori kesalahan

Halaman **Memori kesalahan** membaca apa yang disimpan unit kontrol dan menjelaskannya dengan bahasa sederhana.

<img src="../screenshot-faults.png" alt="Memori kesalahan beserta penjelasannya" width="800">

Untuk setiap kode kamu melihat:

- apakah statusnya **tersimpan**, **tertunda**, atau **permanen**, dan unit kontrol mana yang melaporkannya,
- seberapa mendesak, sama di setiap halaman. Kerusakan yang paling mendesak ada di paling atas dan sudah terbuka,
- penyebab yang umum, apa yang bisa kamu periksa sendiri, dan kisaran biaya kasar,
- di bagian mana komponennya berada di mobil.

| Jenis | Arti |
|---|---|
| Tertunda | Pernah terlihat sekali, belum dipastikan. Lampu peringatan masih mati. |
| Tersimpan | Sudah dipastikan. Lampu mesin biasanya menyala. |
| Permanen | Tidak bisa dihapus secara manual. Mobil menghapusnya setelah melihat sendiri bahwa kesalahannya sudah hilang. |

Sebagian mobil, misalnya Ford, juga mencantumkan setiap kode yang pengujiannya hanya belum dijalankan. Itu bukan kerusakan, jadi Caruspex
tidak menampilkannya.

Untuk rem, kemudi, airbag, dan ABS, Caruspex tidak menjanjikan bahwa kamu masih boleh berkendara. Kode kerusakan tidak bisa mengetahui hal itu.

Kode pabrikan seperti P1xxx artinya berbeda untuk tiap merek. Caruspex memakai arti untuk merek yang
terdeteksi. Kalau hanya satu sumber yang memberikan arti, ia menyatakannya.

## Apa yang harus dilakukan?

Halaman ini memilah semua yang ditemukan Caruspex ke dalam tiga tingkat:

| Tingkat | Arti |
|---|---|
| **Berhenti sekarang** | Jangan lanjutkan perjalanan, matikan mesin, minta bantuan. |
| **Segera ke bengkel** | Anda bisa tetap berkendara, tetapi periksakan dalam beberapa minggu ke depan. |
| **Bisa menunggu** | Sampai servis berikutnya, atau beres sendiri. |

Setiap poin menjelaskan alasannya, kira-kira biayanya, dan apa yang perlu disampaikan ke bengkel. Soket diagnosis tidak bisa mengetahui apakah lampu
mesin *berkedip* atau ada lampu peringatan merah yang menyala, jadi dua kotak centang menanyakannya kepadamu.

<img src="../screenshot-todo.png" alt="Apa yang harus dilakukan, dipilah ke dalam tiga tingkat" width="800">

> Kode kesalahan menyebut sebuah gejala, tidak selalu komponen yang rusak. Rem, airbag, dan kemudi harus ditangani orang yang terlatih.

## Menghapus kesalahan

Caruspex bertanya sebelum menghapus dan membaca memorinya lagi setelahnya.

- **Menghapus bukan memperbaiki.** Kesalahan yang penyebabnya masih ada akan muncul lagi.
- Penghapusan juga mengatur ulang **monitor kesiapan**. Sebelum mobil menyelesaikan beberapa kali perjalanan, uji emisi bisa gagal.
- Freeze frame, yang menunjukkan momen saat kesalahan muncul, akan hilang. Simpan dulu sebuah [laporan](Reports-and-recordings.md).
- **Hapus persisten** mencoba beberapa kali. Jumlah percobaannya ada di pengaturan.

Satu unit kontrol hanya bisa dihapus kalau pemindaian terakhir menemukannya, lihat [Unit kontrol](Control-units.md).

### Apakah perbaikannya bertahan?

Setelah penghapusan, garasi mengingat kodenya. Setelah setiap pembacaan, halaman kerusakan mengatakan apa yang terjadi dengan kode itu: muncul lagi, belum diuji, atau sejauh ini belum muncul lagi. Halaman itu juga bertanya **Akhirnya apa penyebabnya?** Kamu memilih komponennya, dan jawabannya tetap bersama mobil. Jika kode kembali, kamu melihat apa penyebabnya terakhir kali. Kalau mau, kamu membagikan jawabannya: hanya kode, jenis mobil, komponen, dan kalimatmu yang dikirim. Setelah cukup banyak orang bercerita, Caruspex menampilkan apa penyebab suatu kode biasanya.

## Truk

Pada truk dan bus, Caruspex membaca kesalahan aktif dan sebelumnya lewat SAE J1939, beserta lampu yang menyertainya.

## Kamusnya

**Kamus kode kesalahan** dalam mode profesional menjelaskan kode tanpa mobil. Cari berdasarkan kode atau kata, misalnya `P0301` atau
"oxygen sensor", dan saring berdasarkan merek. Kode generik juga ada di
[situs web](https://senseiissei.github.io/Caruspex/en/dtc/index.html), satu halaman per kode.

## Menyimpan daftar

Daftarnya bisa disimpan sebagai CSV, dan semuanya sekaligus sebagai [laporan](Reports-and-recordings.md).
