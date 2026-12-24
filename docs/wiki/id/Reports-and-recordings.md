<!-- en: 16e719f9 -->
# Laporan dan rekaman

## Laporan diagnosis

Laporannya menuangkan kendaraan, pemeriksaan kesehatan, kesalahan, kesiapan, freeze frame, dan uji komponen ke atas kertas, untukmu atau bengkel.

- Di aplikasi: dari garasi selagi mobil tersambung, atau di akhir sebuah pemeriksaan. Di komputer berupa PDF, di ponsel berupa
  halaman HTML yang bisa ditampilkan dan dicetak semua peramban.
- Dari terminal: `caruspex_cli report --port COM5 report.pdf`
- Kode QR bisa meneruskan versi singkatnya ke ponsel lain.

Laporan berisi VIN, karena bengkel memerlukannya. Periksa dulu sebelum meneruskannya.

## Laporan uji

**Baca semua** di halaman awal diakhiri dengan **Buat laporan uji**. Laporan ini ditujukan untuk proyek dan tidak menyertakan VIN
dan nomor polisi. Kamu melihat teksnya dulu dan memutuskan mau menyalin, menyimpan, mengirim email, atau mempostingnya.

## Rekaman

Sebuah rekaman memuat setiap perintah dan setiap jawaban dalam satu sesi. Ini membantu menemukan kesalahan di Caruspex tanpa mobilmu.

1. Buka log di bagian bawah dan tekan **Rekam**.
2. Lakukan apa yang mau direkam, lalu **Hentikan rekaman**.
3. **Bagikan rekaman** membuat salinan untuk orang lain dan menunjukkan apa yang tetap ada di dalamnya.

| Dihapus dari salinan | Tetap ada di dalamnya |
|---|---|
| digit terakhir VIN, port dan alamat adaptor, jam | permintaan dan jawaban, jenis adaptor, protokol, tanggal |

Rekaman bisa diputar ulang di halaman **Hubungkan** atau dengan `--replay <file>`, di aplikasi dan di baris perintah.

## Nilai sebagai CSV

**Nilai langsung** menyimpan berkas CSV, begitu juga `caruspex_cli log`. **Bandingkan perjalanan** membaca keduanya.
