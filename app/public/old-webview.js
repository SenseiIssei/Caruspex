// A page instead of an empty window, when the browser part of the system is too
// old for the app. That is the case on a phone where nobody updates it. This
// file must run there as well: no syntax younger than 2009.
(function () {
  "use strict";
  // [Android, everything else]
  var TEXTS = {
    en: ["Caruspex needs a newer Android System WebView. Please update “Android System WebView” and “Google Chrome” in the Play Store, then open Caruspex again.", "This system is too old for Caruspex. Please update it, then open Caruspex again."],
    de: ["Caruspex braucht ein neueres Android System WebView. Bitte „Android System WebView“ und „Google Chrome“ im Play Store aktualisieren und Caruspex neu öffnen.", "Dieses System ist zu alt für Caruspex. Bitte aktualisieren und Caruspex neu öffnen."],
    es: ["Caruspex necesita una versión más reciente de Android System WebView. Actualiza «Android System WebView» y «Google Chrome» en Play Store y vuelve a abrir Caruspex.", "Este sistema es demasiado antiguo para Caruspex. Actualízalo y vuelve a abrir Caruspex."],
    fr: ["Caruspex a besoin d’une version plus récente d’Android System WebView. Mettez à jour « Android System WebView » et « Google Chrome » dans le Play Store, puis rouvrez Caruspex.", "Ce système est trop ancien pour Caruspex. Mettez-le à jour, puis rouvrez Caruspex."],
    pt: ["O Caruspex precisa de uma versão mais recente do Android System WebView. Atualize “Android System WebView” e “Google Chrome” na Play Store e abra o Caruspex novamente.", "Este sistema é antigo demais para o Caruspex. Atualize-o e abra o Caruspex novamente."],
    it: ["Caruspex richiede una versione più recente di Android System WebView. Aggiorna “Android System WebView” e “Google Chrome” nel Play Store, poi riapri Caruspex.", "Questo sistema è troppo vecchio per Caruspex. Aggiornalo, poi riapri Caruspex."],
    nl: ["Caruspex heeft een nieuwere Android System WebView nodig. Werk ‘Android System WebView’ en ‘Google Chrome’ bij in de Play Store en open Caruspex opnieuw.", "Dit systeem is te oud voor Caruspex. Werk het bij en open Caruspex opnieuw."],
    pl: ["Caruspex wymaga nowszej wersji Android System WebView. Zaktualizuj „Android System WebView” i „Google Chrome” w Sklepie Play, a potem otwórz Caruspex ponownie.", "Ten system jest za stary dla Caruspex. Zaktualizuj go i otwórz Caruspex ponownie."],
    cs: ["Caruspex potřebuje novější Android System WebView. Aktualizujte „Android System WebView“ a „Google Chrome“ v Obchodě Play a otevřete Caruspex znovu.", "Tento systém je pro Caruspex příliš starý. Aktualizujte ho a otevřete Caruspex znovu."],
    ru: ["Caruspex нужна более новая версия Android System WebView. Обновите «Android System WebView» и «Google Chrome» в Play Маркете и снова откройте Caruspex.", "Эта система слишком старая для Caruspex. Обновите её и снова откройте Caruspex."],
    uk: ["Caruspex потребує новішої версії Android System WebView. Оновіть «Android System WebView» і «Google Chrome» у Play Маркеті та знову відкрийте Caruspex.", "Ця система застаріла для Caruspex. Оновіть її та знову відкрийте Caruspex."],
    tr: ["Caruspex için daha yeni bir Android System WebView gerekiyor. Play Store’da “Android System WebView” ve “Google Chrome” uygulamalarını güncelleyip Caruspex’i yeniden açın.", "Bu sistem Caruspex için çok eski. Sistemi güncelleyip Caruspex’i yeniden açın."],
    ar: ["يحتاج Caruspex إلى إصدار أحدث من Android System WebView. حدّث «Android System WebView» و«Google Chrome» من متجر Play ثم افتح Caruspex من جديد.", "هذا النظام قديم جدًا بالنسبة إلى Caruspex. حدّثه ثم افتح Caruspex من جديد."],
    zh: ["Caruspex 需要更新版本的 Android System WebView。请在 Play 商店中更新“Android System WebView”和“Google Chrome”，然后重新打开 Caruspex。", "此系统版本过旧，无法运行 Caruspex。请更新系统，然后重新打开 Caruspex。"],
    "zh-Hant": ["Caruspex 需要較新版本的 Android System WebView。請在 Play 商店更新「Android System WebView」和「Google Chrome」，然後重新開啟 Caruspex。", "此系統版本過舊，無法執行 Caruspex。請更新系統，然後重新開啟 Caruspex。"],
    ja: ["Caruspex には新しいバージョンの Android System WebView が必要です。Play ストアで「Android System WebView」と「Google Chrome」を更新してから、Caruspex をもう一度開いてください。", "このシステムは古いため Caruspex を実行できません。更新してから Caruspex をもう一度開いてください。"],
    ko: ["Caruspex에는 더 최신 버전의 Android System WebView가 필요합니다. Play 스토어에서 ‘Android System WebView’와 ‘Google Chrome’을 업데이트한 다음 Caruspex를 다시 여세요.", "이 시스템은 너무 오래되어 Caruspex를 실행할 수 없습니다. 업데이트한 다음 Caruspex를 다시 여세요."],
    hi: ["Caruspex को Android System WebView का नया संस्करण चाहिए। Play Store में “Android System WebView” और “Google Chrome” अपडेट करें, फिर Caruspex दोबारा खोलें।", "यह सिस्टम Caruspex के लिए बहुत पुराना है। इसे अपडेट करें, फिर Caruspex दोबारा खोलें।"],
    id: ["Caruspex memerlukan Android System WebView yang lebih baru. Perbarui “Android System WebView” dan “Google Chrome” di Play Store, lalu buka Caruspex lagi.", "Sistem ini terlalu lama untuk Caruspex. Perbarui sistem, lalu buka Caruspex lagi."],
    he: ["Caruspex צריכה גרסה חדשה יותר של Android System WebView. יש לעדכן את „Android System WebView” ואת „Google Chrome” בחנות Play ולפתוח שוב את Caruspex.", "המערכת הזאת ישנה מדי בשביל Caruspex. יש לעדכן אותה ולפתוח שוב את Caruspex."]
  };

  window.onload = function () {
    // Everything that runs the app has this (Chrome 93, Safari 15.4).
    if (Object.hasOwn) return;
    setTimeout(function () {
      var root = document.getElementById("root");
      if (!root || root.firstChild) return;
      var tag = String(navigator.language || "en");
      var short = tag.split("-")[0].toLowerCase();
      if (short === "iw") short = "he";
      if (short === "in") short = "id";
      if (short === "zh" && /hant|tw|hk|mo/i.test(tag)) short = "zh-Hant";
      var text = document.createElement("p");
      text.dir = "auto";
      text.style.cssText = "max-width:30em;margin:30vh auto 0;padding:0 24px;font:18px/1.5 sans-serif;color:#1a1c20;background:#fff";
      text.appendChild(document.createTextNode((TEXTS[short] || TEXTS.en)[/Android/.test(navigator.userAgent) ? 0 : 1]));
      document.documentElement.style.background = "#fff";
      document.body.style.background = "#fff";
      root.appendChild(text);
    }, 3000);
  };
})();
