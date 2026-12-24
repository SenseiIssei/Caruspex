<!-- en: e7c0706c -->
# Controllo della salute

Un pulsante, una breve misura e un punteggio da 0 a 100. Ogni punto perso è spiegato.

<img src="../screenshot-health.png" alt="Risultato di un controllo della salute" width="800">

## Come si fa

1. Collegati e avvia il motore. Un motore caldo dà il risultato migliore.
2. Apri **Controllo della salute**, scegli 15, 30 o 90 secondi e avvia.
3. Leggi i risultati dall'alto in basso: i peggiori vengono per primi.

## Cosa viene controllato

Codici errore e spia motore, prontezza, miscela del carburante, sonde lambda, mancate accensioni, raffreddamento e altre
temperature, alimentazione a 12 V, i test dei componenti fatti dall'auto (modo 06) e quanta strada ha percorso l'auto da
quando la memoria è stata cancellata o con la spia accesa. I camion hanno controlli propri.

Ciò a cui l'auto non ha risposto è elencato a parte. Il risultato non pretende mai di sapere più di quello che l'auto ha detto.

## Come si forma il punteggio

Si parte da 100. Ogni nota costa 3 punti, ogni avviso 12, ogni risultato grave 30. Con un avviso il punteggio non supera mai
84, con un risultato grave non supera mai 49, così un grosso problema non può nascondersi dietro tanti risultati buoni. Se
l'auto non risponde a nessuno dei controlli, non c'è punteggio.

## I singoli controlli

Due pagine in modalità Esperto mostrano i dettagli:

- **Controlli ed emissioni**: i monitor di prontezza dalla cancellazione e in questo viaggio, come completare quelli ancora
  aperti, e il freeze frame. La revisione vuole i monitor completi.
- **Monitoraggio dei componenti**: i risultati dei test dell'auto con il valore misurato e i suoi limiti, non solo superato o
  non superato. Sono conservati nel [garage](Garage-and-backup.md), e dal terzo risultato in poi Caruspex mostra se un valore
  si sta avvicinando al suo limite.

**Controlli ed emissioni** ha anche un campo per digitare comandi all'adattatore come `ATI` o `0100`. Sono ammessi solo quelli
che leggono o configurano l'adattatore.
