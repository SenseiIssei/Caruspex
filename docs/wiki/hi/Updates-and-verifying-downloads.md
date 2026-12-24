<!-- en: 939c7ee0 -->
# अपडेट और डाउनलोड की जाँच

## ऐप में अपडेट

Caruspex **एक बार** पूछता है कि क्या वह अपडेट खोज सकता है। हाँ कहने के बाद ही वह GitHub से सबसे नया वर्शन पूछता है, शुरू
होते समय और चलते रहने पर हर छह घंटे में। इसके साथ आपके या आपकी गाड़ी के बारे में कुछ नहीं भेजा जाता। आप कभी भी
[सेटिंग्स](Settings.md#window-and-language) में अपना फ़ैसला बदल सकते हैं।

नया वर्शन आने पर टाइटल बार में एक बटन जल उठता है और आपको कभी बीच में नहीं रोकता।

| पैकेज | अपडेट कैसे होता है |
|---|---|
| Windows, AppImage, macOS | ऐप में एक क्लिक, या चालू करने पर अपने आप |
| .deb, Android | ऐप बताता है कि नया वर्शन है और रिलीज़ पेज खोलता है |
| iPhone टेस्ट वर्शन | Apple के TestFlight से |

अपडेट तभी इंस्टॉल होता है जब उसका सिग्नेचर **ऐप में शामिल दो पब्लिक key** में से किसी एक से मिलता है: रिलीज़ key, या बैकअप
key, जो पहली के खो जाने की सूरत के लिए ऑफ़लाइन रखी गई है। आपकी ख़ुद बनाई कॉपी कभी अपडेट नहीं खोजती।

सुधार सिर्फ़ सबसे नए रिलीज़ को मिलते हैं। पुराने वर्शन के लिए अलग से कोई सुधार नहीं होते।

## डाउनलोड को हाथ से जाँचना

हर रिलीज़ में पैकेज के साथ ये फ़ाइलें होती हैं:

| फ़ाइल | यह क्या है |
|---|---|
| `SHA256SUMS` | हर फ़ाइल का checksum |
| `Caruspex-<version>-provenance.sigstore.json` | GitHub का साइन किया रिकॉर्ड कि फ़ाइलें कैसे बनीं; APK का अपना अलग है, जिसके नाम में `-provenance-android` है |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | सॉफ़्टवेयर के हिस्सों की सूची (SBOM): हर लाइब्रेरी अपने वर्शन के साथ |
| `*.sig` | वे सिग्नेचर जिन्हें अपडेटर जाँचता है |

### Checksum

Linux पर, सारी फ़ाइलें एक फ़ोल्डर में रखकर:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Windows और macOS पर, नतीजे को `SHA256SUMS` की लाइन से मिलाएँ:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### फ़ाइल कहाँ बनी थी

[GitHub CLI](https://cli.github.com/) से आप जाँच सकते हैं कि फ़ाइल इसी रिपॉज़िटरी के रिलीज़ workflow ने बनाई है:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Android सर्टिफ़िकेट

ऐप का हर वर्शन एक ही key से साइन होता है। `apksigner verify --print-certs <file>.apk` में सर्टिफ़िकेट का यही SHA-256
दिखना चाहिए:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

`minisign` से अपडेट सिग्नेचर कैसे जाँचें और ऑफ़लाइन जाँच कैसे करें, यह
[SECURITY.md](../../SECURITY.md#checking-a-download) में है।
