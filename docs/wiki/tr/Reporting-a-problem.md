<!-- en: c2b7611d -->
# Sorun bildirme

## Kolay yol

Başlık çubuğunda veya ayarlarda **Sorun bildir** düğmesine basın. Caruspex cihazınızda bir rapor hazırlar ve onunla
herhangi bir şey olmadan önce size **metnin tamamını** gösterir. İsterseniz bir cümle ekleyin, sonra seçin:

| Yol | Kim neyi görür |
|---|---|
| **GitHub'da bildir** | rapor herkese açıktır, hesabınızın adıyla birlikte |
| **E-posta ile gönder** | yalnızca ben alırım, e-posta adresinizle birlikte |
| **Anonim gönder** | yalnızca ben alırım, adınız olmadan; sunucu IP adresinizi görür ve kaydetmez |

Raporu kopyalayabilir veya kaydedebilirsiniz de. Sunucuya ulaşılamazsa rapor cihazınızda bekler ve daha sonra gider. Uzun bir rapor sıkıştırılmış olarak, sonda tek bir uzun sözcük halinde eklenir. Bu haliyle bile çok uzunsa Caruspex onu kopyalar ve nereye yapıştıracağınızı söyler.

| Raporda olan | Raporda asla olmayan |
|---|---|
| sürüm, sistem, dil | VIN'in son yedi hanesi |
| hata mesajı | seri numaraları ve immobilizer numarası |
| adaptör türü ve protokol | adresler ve adaptörün adı |
| aracın markası, modeli ve yılı | garajdaki notlarınız |
| araca gönderilen son istekler ve yanıtları | ana klasörünüz |
| son sayfalar ve düğmeler ile programın o sırada ne yaptığı | başka bir yere yazdıklarınız |

## Kontrol üniteleri eksik ya da bağlanmıyor

**Aracın tamamını kontrol et** düğmesine bas. Düğme, bağlantı kurulamadığında hatanın yanında, kontrol üniteleri bulunamadığında başlangıç sayfasında, sorun bildirme penceresinde ve ayarlardadır. Kontağı aç, araç dursun ve birkaç dakika bekle. Caruspex yalnızca okur: adaptörü, aracı, her değeri bir kez, arızaları ve her kontrol ünitesini.

Sonunda adaptörün ve aracın söylediği her şeyi süreleriyle içeren **tek bir dosya** olur. Önce hepsine bakabilirsin; bir raporda hiç olmayan orada da yoktur. **Dosyayı gönder** onu sunucuma gönderir ve GitHub'da belirtebileceğin bir numara gösterir. Bu olmazsa: **Kaydet ve e-postayı aç** dosyayı kaydeder, klasöründe gösterir ve bana bir e-posta açar: dosyayı içine sürükle. Lütfen GitHub'a koyma, orada herkes okuyabilir.

## Hangi yol

| Ne | Nereye |
|---|---|
| bir şey çalışmıyor | [hata bildirimi](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| aracımda çalışıyor veya çalışmıyor | [test raporu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| eksik bulduğum bir şey var | [özellik isteği](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| bir sorum var | [tartışmalar](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| bir güvenlik açığı | gizli olarak, bkz. [Güvenlik](Security.md) |
| bir soru ya da GitHub hesabım yok | [dev@senseiissei.dev](mailto:dev@senseiissei.dev) adresine e-posta |

Almanca ve İngilizce, ikisi de olur.

## En çok neler işe yarar

1. Caruspex'in ve sisteminizin sürümü.
2. Aracın markası, modeli, yılı ve motoru.
3. Üzerinde yazan adıyla adaptör.
4. Ne yaptığınız, ne beklediğiniz ve ne olduğu.
5. **Kaydı paylaş** ile oluşturulmuş bir [kayıt](Reports-and-recordings.md#recordings).

**GitHub'daki her şey herkese açıktır.** Tam VIN'inizi, plakanızı veya adınızı paylaşmayın.

Caruspex ile boş zamanımda tek başıma ilgileniyorum. Her raporu okurum, ama ne zaman sıra geleceğine söz veremem.
