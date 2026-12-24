<!-- en: f85ff12c -->
# Sözlük

Uygulamada da **Bilgi** altında bir sözlük vardır.

## Arızalar

| Kelime | Anlamı |
|---|---|
| DTC | *Diagnostic trouble code* (teşhis arıza kodu): P0301 gibi bir arıza kodu. İlk harf alanı gösterir: P aktarma organları, C şasi, B gövde, U ağ. |
| Pending fault | Bekleyen arıza: bir kez görülmüş, henüz doğrulanmamış. Lamba hâlâ sönük. |
| Permanent fault | Kalıcı arıza: elle silinemez. Aracın kendi testi yeniden geçtiğinde araç kaldırır. |
| MIL | *Malfunction indicator lamp* (arıza gösterge lambası): motor arıza lambası. |
| Freeze frame | Donmuş kare: arızanın ortaya çıktığı andaki değerler. |
| Readiness monitors | Hazır olma monitörleri: emisyon parçalarının öz testleri. Silmeden sonra yeniden başlar ve biraz sürüş ister. |
| Drive cycle | Sürüş çevrimi: aracın öz testlerini tamamlayabildiği bir sürüş. |
| Mode 06 | Aracın kendi parça testlerinin sınır değerleriyle sonuçları. |
| Misfire | Ateşleme sorunu: bir silindirdeki karışım yanmadı. Yanıp sönen motor arıza lambası bunu haber verir, çünkü katalitik konvertörü bozabilir. |

## Değerler

| Kelime | Anlamı |
|---|---|
| PID | *Parameter ID* (parametre numarası): bir canlı değerin numarası, örneğin motor devri için 0C. |
| STFT, LTFT | Kısa ve uzun vadeli *fuel trim* (yakıt düzeltmesi): motorun karışımı yüzde olarak ne kadar düzelttiği. |
| Lambda | Havanın yakıta oranı. Benzinli motor için 1 idealdir. |
| SOC | Akünün *state of charge* (şarj durumu) değeri. |
| SOH | *State of health* (sağlık durumu): aracın tahminine göre akünün ilk kapasitesinden geriye kalan. |

## Araç ve ağ

| Kelime | Anlamı |
|---|---|
| ECU | *Electronic control unit* (elektronik kontrol ünitesi): araçtaki birçok küçük bilgisayardan biri. |
| VIN | *Vehicle identification number* (şasi numarası), 17 karakter. |
| OBD-II, EOBD | Her yeni aracın uymak zorunda olduğu teşhis standardı ve Avrupa sürümü. |
| CAN | Kontrol ünitelerini birbirine bağlayan ağ. |
| CAN FD | Daha uzun mesajlı, daha hızlı bir CAN. |
| K-line | K-hattı: eski araçlarda teşhis için yavaş, tek bir kablo. |
| Gateway | Ağ geçidi: teşhis soketi ile diğer ağlar arasındaki kontrol ünitesi. |
| UDS | *Unified Diagnostic Services* (birleşik teşhis hizmetleri): modern kontrol ünitelerinin dili. |
| KWP1281, KWP2000 | Çoğunlukla VW grubunun eski teşhis dilleri. |
| J1939 | Kamyon ve otobüslerin ağ standardı. |
| DoIP | Ağ kablosu üzerinden teşhis. |

## Adaptörler

| Kelime | Anlamı |
|---|---|
| ELM327 | Ucuz adaptörlerin çoğundaki çip ya da onun pek çok kopyası. |
| STN | OBDLink adaptörlerindeki, bir ELM327'den fazlasını anlayan çip. |
| KKL cable | KKL kablosu: K-hattına doğrudan bağlantısı olan bir USB kablosu, VAG 409.1 adıyla da bilinir. |
| ENET cable | ENET kablosu: BMW ve Mini için bir ağ kablosu. |
| J2534, PassThru | Windows'ta profesyonel arayüzlerin sürücüleri için bir standart. |
| Bluetooth LE | *Low Energy* (düşük enerji): eşleştirmesiz yeni Bluetooth ve iPhone'un her uygulamaya açtığı tek Bluetooth. |

## Servis atölyesi

| Kelime | Anlamı |
|---|---|
| Basic setting | Temel ayar: kontrol ünitesi bir parçanın, örneğin gaz kelebeğinin, uç noktalarını öğrenir. |
| Adaptation | Uyarlama: kontrol ünitesinde saklanan bir düzeltme değeri. Caruspex'in bu sürümü yalnızca okur. |
| Output test | Çıkış testi: kontrol ünitesi, duyabilmeniz veya görebilmeniz için parçalarını sırayla hareket ettirir. |
| Coding, flashing | Kodlama, yazılım yükleme: bir kontrol ünitesinin ayarlarını veya programını değiştirmek. Bu sürüm kodlama yapamaz; Caruspex yazılım yüklemeyi ise asla yapmaz. |
