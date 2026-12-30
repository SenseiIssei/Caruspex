<!-- en: 93ca5945 -->
# इंस्टॉल करना

हर वर्शन [रिलीज़ पेज](https://github.com/SenseiIssei/Caruspex/releases/latest) पर है। नीचे के लिंक हमेशा सबसे नया वर्शन
लाते हैं। Caruspex सिर्फ़ वहीं से डाउनलोड करें: कहीं और की कॉपियाँ बदली हुई हो सकती हैं।

| सिस्टम | फ़ाइल | सूचना |
|---|---|---|
| Windows 10 और 11 | [इंस्टॉलर](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | एडमिन अधिकार नहीं चाहिए |
| macOS 13 और नया, Apple Silicon | [डिस्क इमेज](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | Intel वर्शन नहीं है |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | लगभग हर डिस्ट्रीब्यूशन पर चलता है |
| Debian, Ubuntu | [.deb पैकेज](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 और नया | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64-bit ARM, यानी लगभग हर फ़ोन |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | TestFlight से टेस्ट में है, App Store में नहीं |

Windows और macOS के पैकेज **किसी पेड सर्टिफ़िकेट से साइन नहीं हैं**, इसलिए पहली बार चलाने से पहले सिस्टम एक बार पूछता है।
फ़ाइल असली है यह कैसे पक्का करें, यह [अपडेट और डाउनलोड की जाँच](Updates-and-verifying-downloads.md) पर है।

सारे पैकेज GitHub से आते हैं, और मुख्यभूमि चीन से GitHub तक हमेशा पहुँचा नहीं जा सकता। अगर डाउनलोड बीच में टूट जाए, तो बाद में
या किसी दूसरे नेटवर्क पर फिर कोशिश करें। कहीं और कोई आधिकारिक कॉपी नहीं है। अगर फ़ाइल आपको किसी और से मिली है, तो खोलने से पहले उसे जाँच लें।

## Windows

1. इंस्टॉलर चलाएँ। यह कमांड लाइन टूल `caruspex_cli` को सर्च पाथ में भी डाल सकता है, और Microsoft का WebView2 runtime
   तभी इंस्टॉल करता है जब वह मौजूद न हो।
2. अगर SmartScreen कहे कि ऐप अनजान है, तो **अधिक जानकारी** पर क्लिक करें, फिर **फिर भी चलाएँ**।

रिलीज़ पेज पर एक पोर्टेबल zip भी है: उसे खोलें और `caruspex.exe` चलाएँ।

USB एडैप्टर को अंदर लगी चिप के लिए ड्राइवर चाहिए। Windows आम तौर पर उसे अपने आप ढूँढ लेता है। अगर कोई COM पोर्ट न दिखे,
तो [समस्या सुलझाना](Troubleshooting.md#no-port-appears) देखें।

## macOS

1. डिस्क इमेज खोलें और Caruspex को **ऐप्लिकेशन** में खींचें।
2. पहली बार चलाने से मना कर दिया जाता है। **सिस्टम सेटिंग्ज़**, **गोपनीयता और सुरक्षा** खोलें और नीचे **फिर भी खोलें** पर
   क्लिक करें। यह एक ही बार करना होता है।

## Linux

AppImage को executable बनाना होता है, फिर वह चलता है और बाद में ख़ुद को अपडेट करता है:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb पैकेज `apt` से इंस्टॉल होता है:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

सीरियल एडैप्टर `dialout` ग्रुप के होते हैं। अपने आप को एक बार जोड़ें, फिर लॉग आउट करके दोबारा लॉग इन करें:

```bash
sudo usermod -aG dialout $USER
```

## Android

APK खोलें और अपने ब्राउज़र को एक बार अनजान ऐप इंस्टॉल करने की अनुमति दें। Android इसलिए पूछता है क्योंकि ऐप Play Store से
नहीं आता। फ़ोन पर क्या चलता है और क्या नहीं, यह [फ़ोन और टैबलेट](Phones-and-tablets.md) पर है।

## iPhone और iPad

ऐप मौजूद है और Apple के [TestFlight](https://testflight.apple.com/join/R3R5avF2) से टेस्ट में है। यह **अभी App Store में नहीं है**।
यह क्या कर सकता है और क्या नहीं, यह [फ़ोन और टैबलेट](Phones-and-tablets.md#iphone-and-ipad) पर है।

## सिर्फ़ कमांड लाइन टूल

`caruspex_cli` Windows इंस्टॉलर के साथ आता है और रिलीज़ पेज पर Windows, Linux और macOS के लिए अलग आर्काइव के रूप में भी
मिलता है। देखें [कमांड लाइन](Command-line.md)।

## Caruspex हटाना

1. अगर अपना डेटा भी मिटाना चाहें, तो पहले [सेटिंग्स](Settings.md) में **सारा डेटा मिटाएँ** दबाएँ।
2. Windows: **सेटिंग्स**, **ऐप्स**। macOS: Caruspex को **ऐप्लिकेशन** से बाहर खींच दें। Linux: AppImage मिटाएँ या
   `sudo apt remove caruspex` चलाएँ। फ़ोन: ऐप मिटाएँ, उसके साथ उसका डेटा भी मिट जाता है।

जो रिपोर्ट और रिकॉर्डिंग आपने ख़ुद सेव की हैं, वे वहीं रहती हैं जहाँ आपने सेव की थीं।

## चलते समय इसे क्या चाहिए

आराम की हालत में सारे प्रोसेस मिलकर लगभग 220 से 330 MB मेमोरी लेते हैं, जिसमें ज़्यादातर सिस्टम का वेब व्यू है जो इंटरफ़ेस
बनाता है। प्रोग्राम ख़ुद 10 MB से कम लेता है, और प्रोसेसर लगभग ख़ाली रहता है। यह कैसे मापा जाता है, यह
[docs/performance.md](../performance.md) में है।
