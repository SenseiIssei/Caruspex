<!-- en: 46830762 -->
# एडैप्टर और सिस्टम

## क्या कहाँ चलता है

| एडैप्टर | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB पर ELM327 या OBDLink | हाँ | हाँ | हाँ | हाँ, OTG केबल से | नहीं |
| Bluetooth LE | हाँ | हाँ | हाँ | हाँ | हाँ |
| क्लासिक ब्लूटूथ | हाँ | हाँ | तभी जब macOS सीरियल पोर्ट दे | हाँ | नहीं |
| वाई-फ़ाई | हाँ | हाँ | हाँ | हाँ | हाँ |
| KKL और K+DCAN केबल (K-लाइन) | हाँ | हाँ | हाँ | नहीं | नहीं |
| ENET केबल (BMW, Mini), DoIP | हाँ | हाँ | हाँ | नहीं | नहीं |
| SLCAN स्टिक | हाँ | हाँ | हाँ | नहीं | नहीं |
| SocketCAN | नहीं | हाँ | नहीं | नहीं | नहीं |
| J2534 PassThru | हाँ | नहीं | नहीं | नहीं | नहीं |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## पता सीमाएँ

- **iPhone पर OBDLink MX+ और LX**: संभव नहीं। ये क्लासिक ब्लूटूथ इस्तेमाल करते हैं, जिसे Apple सिर्फ़ मंज़ूर निर्माताओं के लिए खोलता है।
- **K+DCAN**: सिर्फ़ K-लाइन मोड, D-CAN नहीं।
- **CAN FD**: सिर्फ़ SocketCAN और J2534 पर।
- **J2534**: सिम्युलेटेड ड्राइवर पर टेस्ट हुआ है, असली डिवाइस पर अभी नहीं।
- **OBDLink**: एक ने एडैप्टर टेस्ट पास किया। एक साथ भेजे जाने वाले अनुरोध और अतिरिक्त नेटवर्क अभी किसी गाड़ी पर पक्के नहीं हुए हैं।
- **एक साथ कई प्रोग्राम**: एडैप्टर एक बार में एक ही की सेवा करता है। दूसरे डायग्नोस्टिक प्रोग्राम और फ़ोन ऐप बंद करें।
