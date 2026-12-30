<!-- en: 6e005ab5 -->
# Gizlilik

Caruspex cihazınızda çalışır. Hesap, bulut ve izleme yoktur.

## Cihazınızda ne saklanır

| Ne | Ne zaman |
|---|---|
| Ayarlar | her zaman |
| Garaj: VIN, kontroller, kilometre, taramalar, yolculuklar, notlarınız | bir araç bağlandıktan sonra |
| Kalibrasyon verileri: seçtiğiniz sensörlerin okumaları; tarih, yer ve VIN olmadan | yalnızca bir araç için açarsanız |
| Kayıtlar, CSV dosyaları, raporlar | yalnızca siz kaydettiğinizde |
| Günlük (log) dosyası | yalnızca açarsanız |
| Çökme ve sorun raporları | yalnızca bir çökmeden sonra veya siz oluşturduğunuzda |

Ayarlardaki **Depolama konumunu aç** klasörü gösterir, **Tüm verileri sil** onu boşaltır.

## İnternet üzerinden ne gider

- **Güncelleme kontrolü**, yalnızca siz evet dedikten sonra. GitHub'a en yeni sürümü sorar. Her web sitesinde olduğu gibi
  GitHub IP adresinizi görür. Sizin veya aracınız hakkında hiçbir şey gönderilmez.
- **Bunun dışında kendiliğinden hiçbir şey.** *GitHub'da bildir* gibi düğmeler yalnızca tarayıcınızı açar.
- **Sonunda neydi?** cihazınızda kalır. **Paylaş** düğmesine basarsanız önce metni görürsünüz, sonra GitHub veya e-posta
  programınız açılır. İçinde VIN yoktur, ama anonim değildir.
- **[Yapay zekâ programları](AI-programs.md)**, yalnızca birini kurarsanız: Caruspex cevaplarını o programa verir ve çoğu
  program bunları yapay zekânın üreticisine gönderir. İçlerindeki VIN kısaltılmıştır.
- Wi-Fi'li adaptörler ve ağ kabloları yerel ağınızda kalır.
- iPhone sürümü güncelleme aramaz. TestFlight'tan gelen test sürümünde Apple'ın kuralları geçerlidir.

## Bir şeyi başkasına vermeden önce

| Dosya | İçerdiği |
|---|---|
| Test raporu | VIN ve plaka yok |
| Sorun raporu | son yedi hanesi olmadan VIN; seri numarası yok, adres yok; kullandığınız sayfalar ve düğmeler var |
| Paylaşılan kayıt | son haneleri olmadan VIN, günün saati yok |
| Teşhis raporu, garaj yedeği, günlük dosyası | **tam VIN** |

Gizlilik sayfasının tamamı [web sitesinde](https://senseiissei.github.io/Caruspex/en/privacy.html).
