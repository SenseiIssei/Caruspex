<!-- en: 9e3b9051 -->
# एडैप्टर और सिस्टम

## क्या कहाँ चलता है

| एडैप्टर | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB पर ELM327 या OBDLink | हाँ | हाँ | हाँ | हाँ, OTG केबल से | नहीं |
| Bluetooth LE | हाँ | हाँ | हाँ | हाँ | हाँ |
| क्लासिक ब्लूटूथ | हाँ | हाँ | तभी जब macOS सीरियल पोर्ट दे | हाँ | नहीं |
| वाई-फ़ाई | हाँ | हाँ | हाँ | हाँ | हाँ |
| KKL केबल (K-लाइन) | हाँ | हाँ | हाँ | सिर्फ़ पढ़ना, OTG केबल के साथ | नहीं |
| K+DCAN केबल (K-लाइन) | हाँ | हाँ | हाँ | नहीं | नहीं |
| ENET केबल (BMW, Mini), DoIP | हाँ | हाँ | हाँ | नहीं | नहीं |
| अपने वाई-फ़ाई वाला ENET एडैप्टर | हाँ | हाँ | हाँ | हाँ | हाँ |
| USB से SLCAN और GVRET | हाँ | हाँ | हाँ | नहीं | नहीं |
| वाई-फ़ाई से SLCAN और GVRET | हाँ | हाँ | हाँ | हाँ | हाँ |
| candleLight स्टिक (CANable, CANtact) | हाँ, बिना ड्राइवर के | SocketCAN के रूप में | हाँ, बिना ड्राइवर के | नहीं | नहीं |
| SocketCAN | नहीं | हाँ | नहीं | नहीं | नहीं |
| J2534 PassThru | हाँ | नहीं | नहीं | नहीं | नहीं |
| OpenDIAG एडाप्टर (USB या Bluetooth LE) | हाँ | हाँ | हाँ | हाँ, OTG केबल के साथ | केवल Bluetooth LE |
| निर्माता के ड्राइवर के साथ PEAK PCAN, Kvaser | हाँ | SocketCAN के रूप में | नहीं | नहीं | नहीं |

"हाँ" का मतलब है कि Caruspex इसे सपोर्ट करता है। गाड़ी पर असल में क्या आज़माया गया, वह [टेस्ट की गई गाड़ियाँ](Tested-cars.md) पर है।

## हर एक क्या कर सकता है

| एडैप्टर | इंजन (OBD-II) | सभी कंट्रोल यूनिट | पुरानी VW ग्रुप गाड़ियाँ | रफ़्तार |
|---|---|---|---|---|
| ELM327 | हाँ | लगभग 2008 से ज़्यादातर गाड़ियाँ | नहीं | ठीक-ठाक |
| OBDLink (STN चिप) | हाँ | हाँ, कुछ Ford और GM के बॉडी नेटवर्क तक भी पहुँचते हैं | नहीं | अच्छी |
| KKL केबल | नहीं | लगभग 1990 से 2004 का VW ग्रुप | हाँ | धीमी, गाड़ी जितनी |
| ENET, DoIP | हाँ | हाँ | नहीं | बहुत अच्छी |
| CAN इंटरफ़ेस | हाँ | हाँ, VW TP 2.0 भी | सिर्फ़ J2534 पर | बहुत अच्छी |

## हर प्रकार को सेट करना

वेबसाइट पर हर प्रकार का अपना पेज है, ड्राइवर, सुझाव और आम समस्याओं के साथ:

- [USB पर ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [ब्लूटूथ पर](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [वाई-फ़ाई पर](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink और STN चिप](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL केबल](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN केबल](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET और candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN स्टिक पहले सुनती हैं

SLCAN, GVRET और candleLight स्टिक शुरू में सिर्फ़ सुनती हैं। Caruspex बस पर जो बिट रेट सुनता है, वही अपनाता है और उसे जानने से
पहले कुछ नहीं भेजता। ट्रकों पर भी यही लागू होता है।

- जब बस चुप हो, तो अपने-आप होने वाली खोज कुछ नहीं भेजती और यह बता देती है। तब **500 kbit/s पर जुड़ें** बटन गाड़ी से उस रेट
  पर पूछता है जो लगभग सभी गाड़ियों का होता है।
- J2534, PCAN, Kvaser और SocketCAN यहाँ ऐसा नहीं कर सकते। वे उसी बिट रेट पर खुलते हैं जो आपने चुना है।

## WiCAN और WiCAN PRO

वाई-फ़ाई पर WiCAN PRO जैसा आता है वैसा ही काम करता है: उसके नेटवर्क से जुड़ें और Caruspex में पता जैसा है वैसा ही रहने दें। WiCAN
में उसकी अपनी सेटिंग्स का प्रोटोकॉल `elm327` होना चाहिए।

दोनों में Bluetooth LE नया होने पर बंद रहता है, और इसके लिए कुछ और कदम चाहिए:

1. एडैप्टर की सेटिंग्स में ब्लूटूथ चालू करें। WiCAN PRO आपका अपना छह अंकों का पासकी चाहता है।
2. WiCAN PRO पर वहीं OBD चिप और ब्लूटूथ के बीच एक कनेक्शन भी जोड़ें।
3. जुड़ते समय आपका डिवाइस वे छह अंक पूछता है। उनके बिना एडैप्टर जवाब नहीं देता। WiCAN PRO नया डिवाइस सिर्फ़ ब्लूटूथ चालू
   होने या उसका बटन दबने के बाद पाँच मिनट तक ही स्वीकार करता है।

iPhone और कंप्यूटर पर Caruspex इन अंकों के लिए 30 सेकंड तक इंतज़ार करता है। ये कदम
[निर्माता के मैनुअल](https://docs.meatpi.com/) से लिए गए हैं। मैंने इसे असली WiCAN के साथ आज़माया नहीं है।

## पता सीमाएँ

- **iPhone पर OBDLink MX+**: सिर्फ़ TestFlight वाले संस्करण से, और असली के साथ अभी आज़माया नहीं गया, देखें [फ़ोन और टैबलेट](Phones-and-tablets.md#iphone-and-ipad)।
- **iPhone पर OBDLink LX**: संभव नहीं। यह क्लासिक ब्लूटूथ इस्तेमाल करता है, जिसे Apple सिर्फ़ मंज़ूर एडैप्टरों के लिए खोलता है।
- **K+DCAN**: सिर्फ़ K-लाइन मोड, D-CAN नहीं।
- **CAN FD**: सिर्फ़ SocketCAN, J2534 और candleLight पर।
- **candleLight, GVRET और वाई-फ़ाई से ENET**: सिर्फ़ सिम्युलेट किए गए डिवाइसों के साथ आज़माए गए हैं, असली के साथ नहीं।
- **Android फ़ोन पर KKL केबल**: अभी किसी फ़ोन या कार पर आज़माया नहीं गया, इसलिए सिर्फ़ पढ़ता है।
- **J2534**: सिम्युलेटेड ड्राइवर पर टेस्ट हुआ है, असली डिवाइस पर अभी नहीं।
- **OBDLink**: एक ने एडैप्टर टेस्ट पास किया। एक साथ भेजे जाने वाले अनुरोध और अतिरिक्त नेटवर्क अभी किसी गाड़ी पर पक्के नहीं हुए हैं।
- **एक साथ कई प्रोग्राम**: एडैप्टर एक बार में एक ही की सेवा करता है। दूसरे डायग्नोस्टिक प्रोग्राम और फ़ोन ऐप बंद करें।
