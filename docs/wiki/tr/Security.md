<!-- en: 1dedbbbb -->
# Güvenlik

## Güvenlik açığı bildirme

Lütfen herkese açık bir konu (issue) olarak **değil**. GitHub'daki
[gizli formu](https://github.com/SenseiIssei/Caruspex/security/advisories/new) kullanın. Onu yalnızca ben görürüm.
Almanca ve İngilizce olur. Ne yazacağınız ve sonrasında ne olacağı [güvenlik politikasındadır](../../SECURITY.md).

Araçların veya adaptörlerin zayıflıkları üreticilerinin işidir.

## Sizi ne korur

- Güncellemeler yalnızca iki anahtardan birinin geçerli imzasıyla kurulur.
- Program ağa hiçbir port açmaz ve dosyalardan veya internetten kod çalıştırmaz.
- Kendi istekleriniz ve elle yazılan komutlar, yalnızca okumaya izin veren bir listeden geçer.
- Her sürüm [doğrulanabilir](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Bağımlılıklar, her değiştiklerinde ve her hafta, bilinen açıkların herkese açık listelerine karşı kontrol edilir.

## Siz neler yapabilirsiniz

- Yalnızca [sürümler sayfasından](https://github.com/SenseiIssei/Caruspex/releases) indirin.
- Kayıtları, değer listelerini ve 3B modelleri yalnızca güvendiğiniz kişilerden açın.
- İşiniz bitince adaptörü çıkarın. Birçoğu yakındaki herkese açıktır.
- Caruspex'i güncel tutun. Düzeltmeler yalnızca en yeni sürüme gelir.

## Siber Dayanıklılık Yasası (Cyber Resilience Act)

Caruspex özgür bir yazılımdır, gelir amaçlı değildir ve özel bir kişi tarafından yapılır. Bu AB yasasını okuduğum
kadarıyla bu nedenle piyasaya sürülmüş bir ürün sayılmaz ve yasanın yükümlülükleri geçerli değildir. Yine de birçoğuna
uyuyorum. CE işareti ve destek sözü yoktur. Bu hukuki danışmanlık değildir.

| Belge | İçinde ne var |
|---|---|
| [Kapsam](../cra/scope.md) | yasa bugün neden geçerli değil |
| [Risk değerlendirmesi](../cra/risk-assessment.md) | neler ters gidebilir ve buna karşı ne yapılıyor |
| [Gereklilikler](../cra/requirements.md) | her gereklilik ve kodda nerede olduğu |
| [Destek](../cra/support.md) | ne beklenebilir, ne beklenemez |
| [Kullanıcı bilgileri](../cra/user-information.md) | yasanın istediği bilgiler |
| [Acil durum planı](../cra/incident.md) | bir şey olduğunda atılacak adımlar |
