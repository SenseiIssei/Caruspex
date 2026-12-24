<!-- en: b4c6cc36 -->
# Sicurezza d'uso e limiti

Caruspex è un progetto libero fatto per passione, senza alcuna garanzia, come dice la [licenza MIT](../../LICENSE). Lo usi a
tuo rischio.

## Regole per te

- **Non usarlo mai mentre guidi.** Impostalo da fermo. Un passeggero può guardare i valori.
- Fai qualsiasi cosa che faccia agire l'auto solo con l'auto parcheggiata e messa in sicurezza, e solo su auto su cui hai il
  diritto di lavorare.
- Caruspex non sostituisce un'officina. Freni, airbag e sterzo vanno lasciati a mani esperte.
- Non toccare il sistema ad alta tensione delle auto elettriche.

## Cosa Caruspex può cambiare in un'auto

Tutto il resto legge soltanto.

| Cosa | Dove | Limiti |
|---|---|---|
| Cancellare i codici errore | Memoria errori, centraline, pagine linea K | chiede prima; una singola centralina solo se l'ultima scansione l'ha trovata |
| Test delle uscite | Cavo KKL | chiede prima; solo motore, climatizzatore ed elettronica centrale; muove componenti veri |
| Impostazione di base della farfalla | Cavo KKL | chiede prima; solo il motore via KWP1281, solo i blocchi 060 e 098 |

Lo strumento da riga di comando può solo cancellare, e lo fa senza chiedere, perché il comando è la decisione.

I comandi digitati a mano e gli elenchi di valori tuoi possono solo leggere. Alcuni valori richiedono la sessione diagnostica
estesa, che Caruspex apre solo per leggerli, vedi [Valori in tempo reale](Live-values.md#values-of-the-maker).

## Cosa non fa questa versione

Non codifica centraline e non scrive valori di adattamento.

## Cosa non fa mai

- fare il flash delle centraline o scrivere nella loro memoria
- chilometraggio, immobilizer, chiavi, dati dell'airbag e degli incidenti, tachigrafi
- codificare freni o sterzo
- disattivare il controllo delle emissioni
- aggirare l'accesso protetto di una centralina, raccogliere o indovinare codici di accesso

Questo non cambierà, e le pull request che lo aggiungono vengono chiuse. Molte di queste cose sono illegali in tanti paesi.

## Limiti del risultato

- Un codice errore indica un sintomo, non sempre la causa.
- I significati possono venire da una sola fonte, e in quel caso l'app lo dice.
- La maggior parte delle auto e degli adattatori non è ancora confermata su un'auto vera, vedi [Auto testate](Tested-cars.md).
- Cancellare non è riparare e può far fallire per un po' la prova delle emissioni.
