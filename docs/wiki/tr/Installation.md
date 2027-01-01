<!-- en: 93ca5945 -->
# Kurulum

Tüm sürümler [sürümler sayfasındadır](https://github.com/SenseiIssei/Caruspex/releases/latest). Aşağıdaki bağlantılar her
zaman en yenisini indirir. Caruspex'i yalnızca oradan indirin: başka yerlerdeki kopyalar değiştirilmiş olabilir.

| Sistem | Dosya | Notlar |
|---|---|---|
| Windows 10 ve 11 | [Yükleyici](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | yönetici hakkı gerektirmez |
| macOS 13 ve üzeri, Apple Silicon | [Disk görüntüsü](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | Intel sürümü yok |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | neredeyse her dağıtımda çalışır |
| Debian, Ubuntu | [.deb paketi](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 ve üzeri | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64 bit ARM, yani neredeyse her telefon |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | TestFlight üzerinden test aşamasında, App Store'da değil |

Windows ve macOS paketleri **ücretli bir sertifikayla imzalanmamıştır**, bu yüzden sistem ilk açılıştan önce bir kez
sorar. Bir dosyanın gerçek dosya olduğundan nasıl emin olacağınız
[Güncellemeler ve indirmeleri doğrulama](Updates-and-verifying-downloads.md) sayfasında anlatılır.

Tüm paketler GitHub'dan gelir ve GitHub'a Çin anakarasından her zaman ulaşılamaz. İndirme yarıda kesilirse daha sonra veya başka bir
ağdan yeniden deneyin. Başka hiçbir yerde resmi bir kopya yoktur. Dosyayı başka birinden aldıysanız açmadan önce kontrol edin.

## Windows

1. Yükleyiciyi çalıştırın. İsterseniz `caruspex_cli` komut satırı aracını arama yoluna da ekler; Microsoft'un WebView2
   çalışma zamanını yalnızca eksikse kurar.
2. SmartScreen uygulamanın tanınmadığını söylerse **Ek bilgi**, ardından **Yine de çalıştır** seçeneğine tıklayın.

Sürümler sayfasında taşınabilir bir zip de vardır: açın ve `caruspex.exe` dosyasını çalıştırın.

USB adaptörleri içlerindeki çip için bir sürücü ister. Windows genellikle kendisi bulur. COM portu görünmüyorsa
[Sorun giderme](Troubleshooting.md#no-port-appears) sayfasına bakın.

## macOS

1. Disk görüntüsünü açın ve Caruspex'i **Uygulamalar** klasörüne sürükleyin.
2. İlk açılış reddedilir. **Sistem Ayarları**, **Gizlilik ve Güvenlik** bölümünü açın ve en altta **Yine de Aç**
   düğmesine tıklayın. Bu yalnızca bir kez gerekir.

## Linux

AppImage'ı önce çalıştırılabilir yapmanız gerekir; sonra açılır ve ileride kendini günceller:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb paketi `apt` ile kurulur:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Seri adaptörler `dialout` grubuna aittir. Kendinizi bir kez ekleyin, sonra oturumu kapatıp yeniden açın:

```bash
sudo usermod -aG dialout $USER
```

## Android

APK'yı açın ve tarayıcınıza bilinmeyen uygulamaları yüklemesi için bir kez izin verin. Uygulama Play Store'dan gelmediği
için Android bunu sorar. Telefonda neyin çalışıp neyin çalışmadığı [Telefonlar ve tabletler](Phones-and-tablets.md)
sayfasındadır.

## iPhone ve iPad

Uygulama hazır ve Apple'ın [TestFlight](https://testflight.apple.com/join/R3R5avF2)'ı üzerinden test ediliyor. **Henüz App Store'da değil**.
Neleri yapabildiği ve neleri yapamadığı
[Telefonlar ve tabletler](Phones-and-tablets.md#iphone-and-ipad) sayfasındadır.

## Yalnızca komut satırı aracı

`caruspex_cli`, Windows yükleyicisiyle birlikte gelir; ayrıca sürümler sayfasında Windows, Linux ve macOS için ayrı bir
arşiv olarak da bulunur. Bkz. [Komut satırı](Command-line.md).

## Caruspex'i kaldırma

1. Verileriniz de silinsin istiyorsanız önce [ayarlarda](Settings.md) **Tüm verileri sil** düğmesine basın.
2. Windows: **Ayarlar**, **Uygulamalar**. macOS: Caruspex'i **Uygulamalar** klasöründen sürükleyip çıkarın. Linux:
   AppImage'ı silin veya `sudo apt remove caruspex` komutunu çalıştırın. Telefon: uygulamayı silin, verileri de silinir.

Kendiniz kaydettiğiniz raporlar ve kayıtlar, kaydettiğiniz yerde kalır.

## Çalışırken neye ihtiyaç duyar

Boştayken tüm süreçler birlikte yaklaşık 220 ila 330 MB bellek kullanır; bunun çoğu arayüzü çizen sistem web
görünümüdür. Programın kendisi 10 MB'tan az yer tutar ve işlemci neredeyse tamamen boştadır. Bunun nasıl ölçüldüğü
[docs/performance.md](../performance.md) dosyasındadır.
