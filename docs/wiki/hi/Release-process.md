<!-- en: 7be16d1a -->
# रिलीज़ की प्रक्रिया

रिलीज़ सिर्फ़ मैं, मेंटेनर, बनाता हूँ। यह पेज दिखाता है कि कैसे, ताकि आप जानें कि पैकेज कहाँ से आते हैं।

1. `bash tools/release.sh <version>` एक branch तैयार करता है: वर्शन, जर्मन और अंग्रेज़ी में बदलावों की सूची, सारी जाँचें, पैकेज,
   एक smoke test और नए स्क्रीनशॉट। यह कुछ प्रकाशित नहीं करता।
2. branch किसी भी दूसरे pull request की तरह बन जाती है।
3. merge के बाद मैं `v<version>` tag push करता हूँ। सिर्फ़ tag से रिलीज़ शुरू होता है।
4. CI Windows, Linux और macOS पर पैकेज बनाता है, हर एक को इंस्टॉल करके चलाता है।
5. रिलीज़ job dependency के audit और sanitizers का इंतज़ार करता है। वह वर्शन जाँचता है, अपडेट पैकेज साइन करता है और सब कुछ
   checksum, build provenance और सामग्री सूचियों (SBOM) के साथ प्रकाशित करता है।
6. Android ऐप अपने अलग job में साइन होता है। iPhone ऐप TestFlight पर जाता है।

pull request और fork को कभी कोई signing key नहीं दिखती।

## यूज़र को इससे क्या मिलता है

- updater सिर्फ़ ऐप में शामिल दो key में से किसी एक से साइन किए पैकेज स्वीकार करता है।
- कोई भी फ़ाइल जाँच सकता है, देखें [अपडेट और डाउनलोड की जाँच](Updates-and-verifying-downloads.md)।

सारे वर्शन के बदलावों की सूचियाँ [changelog](../../changelog) में हैं, चेकलिस्ट
[docs/cra/release-checklist.md](../cra/release-checklist.md) में।
