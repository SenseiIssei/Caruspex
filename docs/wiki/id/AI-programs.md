<!-- en: 92619711 -->
# Program AI

Program AI di komputermu bisa membaca mobil lewat Caruspex. Kamu bertanya dengan kata-katamu sendiri, misalnya "Apa yang salah dengan mobil saya?", AI memilih apa yang perlu dicek, dan Caruspex yang membacanya. Ini berfungsi dengan setiap program yang mendukung *Model Context Protocol* (MCP).

**Sejauh ini hal ini hanya diuji dengan mobil demo, rekaman, dan adaptor simulasi, belum di mobil asli.**

## Sebelum mulai

- **Jawabannya dikirim ke AI yang kamu pilih**, pada kebanyakan program ke server pembuatnya. Karena itu VIN dipersingkat dan nomor seri tidak disertakan. Garasi tidak pernah dibaca.
- **Hanya saat mobil diparkir**, jangan pernah sambil mengemudi.
- **AI bisa salah.** Caruspex mengatakan apa yang diukur. Apa yang disimpulkan AI darinya adalah urusan AI itu sendiri. Kode kerusakan menunjuk sebuah rangkaian, bukan komponen yang harus dibeli.

## Menyiapkannya

1. Kamu butuh [alat baris perintah](Command-line.md) `caruspex_cli`. Penginstal Windows sudah menyertakannya.
2. Daftarkan di program AI-mu sebagai server lokal: jalur lengkap `caruspex_cli` sebagai perintah dan `mcp` sebagai argumen. Entri persis untuk tiap program ada di [docs/mcp.md](../mcp.md#setting-it-up).
3. Coba tanpa mobil: minta AI menyambung ke mobil demo.

Program AI menjalankan Caruspex sendiri dan mengakhirinya lagi. Tidak ada port jaringan yang dibuka.

## Apa yang bisa dilakukan AI

| Ia bisa | Perlu mobil |
|---|---|
| menjelaskan kode kerusakan, mencari model beserta soketnya, menampilkan daftar adaptor | tidak |
| membaca kerusakan, nilai langsung, kesiapan, unit kontrol, dan pemeriksaan kesehatan | ya |
| menghapus kerusakan mesin dan transmisi, hanya kalau kamu mengizinkannya sejak awal | ya |

Tidak ada coding, tidak ada uji aktuator, dan tidak ada perintah yang diketik manual. Alat-alat itu tidak ada di sana.

## Membiarkannya ikut membaca bersama aplikasi

Saat Caruspex terbuka dan tersambung, AI bisa memakai koneksi ini, juga dengan adaptor Bluetooth LE, yang tidak bisa dibukanya sendiri. Nyalakan di [pengaturan](Settings.md) di bagian **AI ikut membaca**. Ini berakhir saat kamu menutup Caruspex.

- AI hanya bisa membaca di sana. Penghapusan tidak mungkin dengan cara ini.
- Apa yang kamu klik didahulukan. Kamu bisa mengecilkan Caruspex atau bekerja di jendela lain, AI tetap lanjut membaca.
- Untuk mobil tanpa VIN, model yang kamu pilih di Caruspex berlaku juga untuk AI.
- Bilah judul menunjukkan bahwa fitur ini menyala dan apa yang sedang dibaca. **Yang sudah dibaca AI** mencantumkan permintaan terakhir.

## Mengizinkannya menghapus kerusakan

Tanpa argumen `--allow-clear` dan sebuah folder, AI tidak bisa menghapus apa pun. Dengan itu, Caruspex lebih dulu menyimpan kodenya ke folder tersebut. Lalu program AI-mu menampilkan pertanyaan dari Caruspex berisi kode-kode itu. Hanya jawaban ya darimu di sana yang berlaku, dan hanya satu kali. Baca dulu [apa akibat penghapusan](Faults-and-what-to-do.md#clearing-faults).

## Baik untuk diketahui

- Satu adaptor melayani satu program pada satu waktu. Putuskan dulu sambungan di aplikasi, atau biarkan AI ikut membaca.
- Adaptor Wi-Fi dengan alamat selain `192.168.0.10:35000` harus diizinkan dengan `--wifi`.
- **Toyota 4Runner tahun 2003 dan 2004:** tambahkan `--no-can`, lihat [Protokol](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Semua argumen dan bantuan untuk masalah ada di [docs/mcp.md](../mcp.md).
