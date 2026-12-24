<!-- en: c82049dd -->
# Arızalar ve yapılacaklar

## Arıza belleği

**Arıza belleği** sayfası, kontrol ünitelerinin kaydettiklerini okur ve sade bir dille açıklar.

<img src="../screenshot-faults.png" alt="Açıklamalarıyla arıza belleği" width="800">

Her kod için şunları görürsünüz:

- **kayıtlı**, **bekleyen** veya **kalıcı** olup olmadığı ve hangi kontrol ünitesinin bildirdiği,
- bir trafik ışığı ve ilk sorunun cevabı: *yola devam edebilir miyim?*
- yaygın nedenler, kendiniz neleri kontrol edebileceğiniz ve kabaca bir maliyet aralığı,
- parçanın araçta nerede olduğu.

| Tür | Anlamı |
|---|---|
| Bekleyen | Bir kez görüldü, henüz doğrulanmadı. Uyarı lambası hâlâ sönük. |
| Kayıtlı | Doğrulandı. Motor arıza lambası genellikle yanar. |
| Kalıcı | Elle silinemez. Araç, arızanın giderildiğini kendisi gördükten sonra kaldırır. |

P1xxx gibi üretici kodları her markada farklı bir anlama gelir. Caruspex, tespit ettiği markanın anlamını kullanır. Bir
anlam yalnızca tek bir kaynaktan geliyorsa bunu belirtir.

## Ne yapmalı?

Bu sayfa, Caruspex'in bulduğu her şeyi üç basamağa ayırır:

| Basamak | Anlamı |
|---|---|
| **Hemen durun** | Yola devam etmeyin, motoru kapatın, yardım çağırın. |
| **Yakında servise** | Yola devam edebilirsiniz, ama önümüzdeki haftalarda baktırın. |
| **Bekleyebilir** | Bir sonraki bakıma kadar, ya da kendiliğinden düzelir. |

Her madde nedenini, neye mal olabileceğini ve serviste ne söylemeniz gerektiğini yazar. Teşhis soketi, motor arıza
lambasının *yanıp söndüğünü* ya da kırmızı bir uyarı ışığının yandığını bilemez; bu yüzden iki kutu bunu size sorar.

<img src="../screenshot-todo.png" alt="Üç basamağa ayrılmış yapılacaklar" width="800">

> Arıza kodu bir belirtiyi adlandırır, her zaman bozuk parçayı değil. Frenler, hava yastıkları ve direksiyon ehil ellerde
> olmalıdır.

## Arızaları silme

Caruspex silmeden önce sorar, sonra belleği yeniden okur.

- **Silmek onarmak değildir.** Nedeni hâlâ duran bir arıza geri gelir.
- Silme, **hazır olma monitörlerini** de sıfırlar. Araç birkaç sürüş tamamlayana kadar emisyon testinden kalabilir.
- Arızanın ortaya çıktığı anı gösteren freeze frame kaybolur. Önce bir [rapor](Reports-and-recordings.md) kaydedin.
- **Kalıcı silme** birkaç kez dener. Deneme sayısı ayarlardadır.

Tek bir kontrol ünitesi yalnızca son taramada bulunmuşsa silinebilir, bkz. [Kontrol üniteleri](Control-units.md).

## Kamyonlar

Caruspex, kamyon ve otobüslerde aktif ve önceki arızaları, ilgili lambalarla birlikte SAE J1939 üzerinden okur.

## Kod sözlüğü

Profesyonel moddaki **Arıza kodu sözlüğü**, kodları araç olmadan açıklar. Koda veya kelimeye göre arayın, örneğin `P0301`
ya da "oksijen sensörü", ve markaya göre süzün. Genel kodlar [web sitesinde](https://senseiissei.github.io/Caruspex/en/dtc/index.html)
de vardır, her biri için bir sayfa.

## Listeyi kaydetme

Liste CSV olarak, her şey birlikte ise [rapor](Reports-and-recordings.md) olarak kaydedilebilir.
