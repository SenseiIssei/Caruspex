<!-- en: e7c0706c -->
# Sağlık kontrolü

Tek bir düğme, kısa bir ölçüm ve 0 ile 100 arasında bir puan. Kaybedilen her puan açıklanır.

<img src="../screenshot-health.png" alt="Sağlık kontrolü sonucu" width="800">

## Nasıl yapılır

1. Bağlanın ve motoru çalıştırın. Isınmış bir motor en iyi sonucu verir.
2. **Sağlık kontrolü** sayfasını açın, 15, 30 veya 90 saniyeyi seçin ve başlatın.
3. Bulguları yukarıdan aşağıya okuyun: en kötüleri önce gelir.

## Neler kontrol edilir

Arıza kodları ve motor arıza lambası, hazır olma durumu, yakıt karışımı, oksijen sensörleri, ateşleme sorunları, soğutma
ve diğer sıcaklıklar, 12 V beslemesi, aracın kendi parça testleri (mod 06) ve bellek silindiğinden beri ya da lamba
yanarken aracın ne kadar yol yaptığı. Kamyonların kendi kontrolleri vardır.

Aracın yanıt vermedikleri ayrıca listelenir. Sonuç, aracın söylediğinden fazlasını bildiğini asla iddia etmez.

## Puan nasıl hesaplanır

100'den başlar. Her bildirim 3, her uyarı 12, her ciddi bulgu 30 puan götürür. Bir uyarı varsa puan asla 84'ün, ciddi bir
bulgu varsa asla 49'un üzerine çıkmaz; böylece büyük bir sorun, pek çok iyi sonucun arkasına saklanamaz. Araç hiçbir
kontrole yanıt vermezse puan verilmez.

## Tek tek kontroller

Profesyonel moddaki iki sayfa ayrıntıları gösterir:

- **Kontroller ve emisyon**: silmeden bu yana ve bu sürüşteki hazır olma monitörleri, açık kalanların nasıl
  tamamlanacağı ve freeze frame. Araç muayenesi monitörlerin tamamlanmış olmasını ister.
- **Bileşen izleme**: aracın kendi testlerinin sonuçları; yalnızca geçti veya kaldı değil, ölçülen değer ve sınırlarıyla.
  [Garajda](Garage-and-backup.md) saklanır ve üçüncü sonuçtan itibaren Caruspex bir değerin sınırına doğru gidip
  gitmediğini gösterir.

**Kontroller ve emisyon** sayfasında ayrıca `ATI` veya `0100` gibi elle yazılan adaptör komutları için bir alan vardır.
Yalnızca okuyan veya adaptörü ayarlayan komutlara izin verilir.
