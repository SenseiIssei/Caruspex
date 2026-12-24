<!-- en: 210e3d1b -->
# बिल्ड और टेस्ट

पूरी गाइड [CONTRIBUTING.md](../../CONTRIBUTING.md) है। यह पेज आपको शुरू करवाता है।

## आपको क्या चाहिए

- `rustfmt` और `clippy` के साथ Rust {{rust}} या नया
- npm के साथ Node 26
- टूल के लिए Python 3.12 (सिर्फ़ standard library); Windows पर `python` की जगह `py -I` लिखें
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: WebView2 runtime, जो Windows 10 और 11 में होता है

## पहला बिल्ड

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

इंटरफ़ेस ऐप के अंदर बिल्ड होता है, इसलिए पहली `cargo` कमांड से पहले और `app/src` में बदलाव के बाद उसे बिल्ड करें।

## काम करते समय

| कमांड | आपको क्या मिलता है |
|---|---|
| `npm --prefix app run dev:app` | live reload के साथ ऐप |
| `npm --prefix app run dev` | सिर्फ़ इंटरफ़ेस ब्राउज़र में, `http://localhost:5287/?demo` पर |
| `cargo run -p caruspex-cli -- read --demo` | डेमो गाड़ी के साथ कमांड लाइन टूल |
| `python tools/mock_elm327.py --can` | `127.0.0.1:35000` पर सिम्युलेटेड एडैप्टर |

टेस्ट के लिए अलग गैराज इस्तेमाल करें, ताकि आपका साफ़ रहे: `CARUSPEX_GARAGE` को किसी फ़ाइल पर या `CARUSPEX_PROFILE_DIR` को
किसी फ़ोल्डर पर सेट करें।

## टेस्ट

किसी टेस्ट को गाड़ी या एडैप्टर नहीं चाहिए।

```bash
cargo test --workspace
npm --prefix app test
```

pull request को जो कुछ पास करना होता है, वह सब एक कमांड से, ऑफ़लाइन चलता है:

```bash
bash tools/check_all.sh
```

यह किसी फ़ेल के बाद भी चलता रहता है और आख़िर में सारे फ़ेल गिनाता है। CI यही Windows, Linux और macOS पर चलाता है और पैकेज बनाता है।

## आपका pull request

1. `main` के लिए एक सुधार या एक फ़ीचर।
2. बताएँ कि क्या बदला, क्यों, और आपने कैसे टेस्ट किया: डेमो गाड़ी, रिकॉर्डिंग या असली गाड़ी।
3. [कोड शैली और सुरक्षा नियम](Code-style-and-safety-rules.md) मानें।
4. आपका योगदान MIT लाइसेंस के तहत प्रकाशित होता है।
