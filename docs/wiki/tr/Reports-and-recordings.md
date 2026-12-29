<!-- en: beef3d2d -->
# Raporlar ve kayıtlar

## Teşhis raporu

Rapor, sizin veya servis için aracı, sağlık kontrolünü, arızaları, hazır olma durumunu, freeze frame'i ve parça testlerini
kâğıda döker.

- Uygulamada: araç bağlıyken garajdan veya bir kontrolün sonunda. Bilgisayarda PDF, telefonda her tarayıcının
  gösterip yazdırabileceği bir HTML sayfasıdır.
- Terminalden: `caruspex_cli report --port COM5 report.pdf`
- Bir QR kodu, kısa bir sürümünü başka bir telefona aktarabilir. VIN'den yalnızca marka, model ve yıl görünür.

Servisin ihtiyacı olduğu için raporda VIN bulunur. Başkasına vermeden önce gözden geçirin.

## Test raporu

Ana sayfadaki **Her şeyi oku**, sonunda **Test raporu oluştur** seçeneğini sunar. Bu rapor proje içindir; VIN ve plaka
yer almaz. Önce metni görür, sonra kopyalamaya, kaydetmeye, e-postayla göndermeye veya yayımlamaya siz karar verirsiniz.

## Kayıtlar

Bir kayıt, oturumdaki her komutu ve her yanıtı içerir. Caruspex'teki bir hatayı aracınız olmadan bulmaya yarar.

1. Alttaki günlüğü (log) açın ve **Kaydet** düğmesine basın.
2. Kaydetmek istediğiniz işlemi yapın, sonra **Kaydı durdur** düğmesine basın.
3. **Kaydı paylaş**, başkaları için bir kopya oluşturur ve içinde nelerin kaldığını gösterir.

| Kopyadan çıkarılan | Kopyada kalan |
|---|---|
| VIN'in son haneleri, adaptörün portu ve adresi, günün saati, seri numaraları ve servis kodları | istekler ve yanıtlar, adaptör türü, protokol, tarih |

Bir kayıt, uygulamada ve komut satırında **Bağlan** sayfasından veya `--replay <file>` ile oynatılabilir.

## Günlük

Günlük, Caruspex ile aracın birbirine ne söylediğini gösterir. VIN, seri numaraları ve adresler orada gizlidir, böylece bir ekran
görüntüsü onları ele vermez. **Kopyala** metnin tamamını alır, örneğin GitHub'da bir soru için, ve adaptörün adını da dışarıda
bırakır. VIN'den en fazla marka, model ve yıl kalır.

[Ayarlardan](Settings.md) açabileceğiniz günlük dosyası her şeyi içerir. Onu paylaşmayın.

## CSV olarak değerler

**Canlı değerler** CSV dosyaları kaydeder, `caruspex_cli log` da öyle. **Sürüşleri karşılaştır** ikisini de okur.
