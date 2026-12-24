<!-- en: b4c6cc36 -->
# Güvenlik ve sınırlar

Caruspex, [MIT lisansının](../../LICENSE) da söylediği gibi hiçbir garantisi olmayan ücretsiz bir hobi projesidir. Riski
size ait olmak üzere kullanırsınız.

## Sizin için kurallar

- **Sürüş sırasında asla kullanmayın.** Park halindeyken hazırlayın. Değerleri bir yolcu izleyebilir.
- Aracın bir şey yapmasına yol açan her işlemi yalnızca araç park edilmiş ve emniyete alınmışken, yalnızca üzerinde
  çalışmaya yetkili olduğunuz araçlarda yapın.
- Caruspex servisin yerini tutmaz. Frenler, hava yastıkları ve direksiyon ehil ellerde olmalıdır.
- Elektrikli araçların yüksek voltaj sistemine dokunmayın.

## Caruspex araçta neyi değiştirebilir

Geri kalan her şey yalnızca okur.

| Ne | Nerede | Sınırlar |
|---|---|---|
| Arıza kodlarını silme | Arıza belleği, kontrol üniteleri, K-hattı sayfaları | önce sorar; tek bir kontrol ünitesi yalnızca son taramada bulunmuşsa |
| Çıkış testi | KKL kablosu | önce sorar; yalnızca motor, klima ve merkezi elektrik; gerçek parçaları hareket ettirir |
| Gaz kelebeğinin temel ayarı | KKL kablosu | önce sorar; yalnızca KWP1281 üzerinden motor, yalnızca 060 ve 098 blokları |

Komut satırı aracı yalnızca silebilir ve bunu sormadan yapar, çünkü komutun kendisi karardır.

Elle yazılan komutlar ve kendi değer listeleriniz yalnızca okuyabilir. Bazı değerler, Caruspex'in yalnızca onları okumak
için açtığı genişletilmiş teşhis oturumunu gerektirir, bkz. [Canlı değerler](Live-values.md#values-of-the-maker).

## Bu sürümün yapmadıkları

Kontrol ünitelerini kodlamaz ve uyarlama değeri yazmaz.

## Asla yapmadıkları

- kontrol ünitelerine yazılım yükleme veya belleklerine yazma
- kilometre, immobilizer, anahtarlar, hava yastığı ve kaza verileri, takograflar
- frenleri veya direksiyonu kodlama
- emisyon kontrolünü kapatma
- bir kontrol ünitesinin korumalı erişimini aşma, erişim kodlarını toplama veya tahmin etme

Bu değişmeyecek; bunu ekleyen pull request'ler kapatılır. Bunların çoğu birçok ülkede yasa dışıdır.

## Sonucun sınırları

- Arıza kodu bir belirtiyi adlandırır, her zaman nedeni değil.
- Anlamlar tek bir kaynaktan gelebilir; o zaman uygulama bunu söyler.
- Çoğu araç ve adaptör henüz gerçek bir araçta doğrulanmadı, bkz. [Test edilen araçlar](Tested-cars.md).
- Silmek onarmak değildir ve aracın bir süre emisyon testinden kalmasına yol açabilir.
