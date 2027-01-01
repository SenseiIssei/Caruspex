<!-- en: db23fa71 -->
# आर्किटेक्चर

Caruspex Rust में एक अकेला Cargo workspace है, जिसके ऊपर Tauri ऐप है। इंटरफ़ेस सिस्टम के वेब व्यू में React और TypeScript से
बना है। पूरा नक़्शा [docs/ARCHITECTURE.md](../ARCHITECTURE.md) है, यह उसका सार है।

```mermaid
flowchart TD
  page["पेज<br/>app/src"] -- कमांड --> tauri["Tauri कमांड"]
  tauri -- काम --> worker["वर्कर थ्रेड"]
  worker --> protocol["प्रोटोकॉल"]
  protocol --> transport["ट्रांसपोर्ट"]
  transport --> adapter["एडैप्टर"]
  adapter --> car["गाड़ी"]
  worker -- घटनाएँ --> page
```

## मूल विचार

- **कनेक्शन एक ही thread के पास है।** worker एक के बाद एक काम करता है। इंटरफ़ेस को कभी गाड़ी का इंतज़ार नहीं करना पड़ता।
- **सब कुछ ELM327 जैसा दिखता है।** नेटवर्क केबल, CAN इंटरफ़ेस, डेमो गाड़ी और रिकॉर्डिंग ऐसी चीज़ पर ख़त्म होते हैं जो ELM327
  की तरह जवाब देती है। ऊपर के प्रोटोकॉल को इससे मतलब नहीं कि नीचे क्या है।
- **गाड़ी की ज़रूरत नहीं।** डेमो गाड़ी और रिकॉर्डिंग साधारण transport हैं, इसलिए सारे टेस्ट बिना हार्डवेयर के चलते हैं।

## Crates

| Crate | उसमें क्या है |
|---|---|
| `caruspex-link` | एडैप्टर तक के रास्ते: सीरियल, TCP, ब्लूटूथ, K-लाइन, ELM327 ड्राइवर |
| `caruspex-net` | ENET, DoIP और कच्चे CAN इंटरफ़ेस, अपने transport protocol के साथ |
| `caruspex-j2534` | J2534 ड्राइवर और 32-bit वालों के लिए helper |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-line, J1939 |
| `caruspex-data` | फ़ॉल्ट कोड, PID, कंट्रोल यूनिट के पते |
| `caruspex-vehicles` | VIN, वाहन कैटलॉग, सॉकेट, माप, रिकॉल |
| `caruspex-record` | रिकॉर्डिंग, replay, निर्माता के मानों के पैक, समस्या रिपोर्ट |
| `caruspex-analysis`, `caruspex-advice` | हेल्थ चेक, पुरानी गाड़ी की जाँच, बैटरी टेस्ट; क्या करें |
| `caruspex-demo` | डेमो गाड़ी और ट्रक |
| `caruspex-tune` | ट्यूनिंग सिम्युलेटर, गाड़ी तक किसी रास्ते के बिना |
| `caruspex-pdf` | एक छोटा PDF writer |
| `caruspex-i18n` | 20 भाषाएँ |
| `caruspex-mcp`, `caruspex-local` | AI प्रोग्रामों के लिए सर्वर, और उसके तथा खुले ऐप के बीच का कनेक्शन |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | कमांड लाइन टूल, कोड खोज, ब्राउज़र वर्शन |
| `app/src-tauri` | ऐप: विंडो, worker, सेटिंग्स, गैराज, updater |

Rust कोड के नियम [crates/README.md](../../crates/README.md) में हैं।

## एक क्लिक का पीछा

"फ़ॉल्ट मेमोरी पढ़ें" `FaultsPage.tsx` से `commands.rs` की कमांड `read_faults` से होता हुआ एक job के रूप में worker तक जाता है,
वहाँ से `caruspex_protocols::Obd2` और ELM327 ड्राइवर से होकर एडैप्टर तक। जवाब `faults` event के रूप में लौटता है। हर command
और event `app/src/api/contract.ts` में घोषित है। साधारण ब्राउज़र में Rust की जगह एक सिम्युलेटेड backend लेता है।

## छोटा और तेज़

मापी गई संख्याएँ, benchmark और guard test [docs/performance.md](../performance.md) में हैं।
