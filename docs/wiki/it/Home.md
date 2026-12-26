<!-- en: b14d2a6e -->
# Caruspex

**Caruspex legge quello che la tua auto ha memorizzato e te lo spiega in parole semplici.** È un programma di diagnosi
gratuito per auto, moto e camion: inserisci un adattatore nella presa diagnostica, ti colleghi e vedi gli errori, cosa
significano, quanto sono urgenti e cosa fare. Funziona su Windows, Linux, macOS e Android, parla 19 lingue e va senza
account, senza pubblicità e senza internet. Un'app per iPhone è in fase di test.

Questo wiki descrive la versione **{{version}}**.

<img src="../screenshot-overview.png" alt="Pagina iniziale di Caruspex con l'auto demo" width="800">

## Per chi è

- **Chi ha un'auto** e vuole sapere cosa significa una spia prima di andare in officina.
- **Chi compra un'auto usata** e vuole guardare dietro una memoria errori appena cancellata.
- **Meccanici per passione** che hanno bisogno di valori in tempo reale, di tutte le centraline e dei blocchi di misura
  delle auto meno recenti del gruppo Volkswagen.
- **Sviluppatori** che vogliono un nucleo di diagnosi aperto in Rust, uno strumento da riga di comando o dati liberi sulle auto.

## Da dove cominciare

| Voglio ... | Pagina |
|---|---|
| installarlo | [Installazione](Installation.md) |
| sapere quale adattatore comprare | [Scegliere un adattatore](Choosing-an-adapter.md) |
| collegarmi alla mia auto per la prima volta | [Primo collegamento](First-connection.md) |
| dare un'occhiata senza auto | [Auto demo](Demo-car.md) |
| capire un codice errore | [Errori e cosa fare](Faults-and-what-to-do.md) |
| sapere se la mia auto è supportata | [Veicoli e copertura](Vehicles-and-coverage.md) |
| risolvere un collegamento che non funziona | [Risoluzione dei problemi](Troubleshooting.md) |
| usarlo in uno script | [Riga di comando](Command-line.md) |
| compilarlo o modificarlo | [Compilazione e test](Building-and-testing.md) |

## Tutto quello che c'è in questo wiki

{{map}}

## Leggi prima questo

- **Finora sono state provate solo poche auto vere.** La maggior parte di Caruspex è testata con centraline simulate.
  L'elenco onesto è in [Auto testate](Tested-cars.md), e un rapporto dalla tua auto aiuta molto.
- **Caruspex per lo più legge.** Cosa può cambiare in un'auto, e cosa non fa mai, è spiegato in
  [Sicurezza d'uso e limiti](Safety-and-limits.md).
- **Non usarlo mai mentre guidi.** Impostalo con l'auto parcheggiata.

## Altri posti

- [Scarica l'ultima versione](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Sito della documentazione](https://senseiissei.github.io/Caruspex/en/index.html) in 18 lingue
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), un prototipo per Chrome ed Edge che non richiede installazione
- [Database dei codici errore](https://senseiissei.github.io/Caruspex/en/dtc/index.html), una pagina per ogni codice generico
- Domande: [chiedi nelle discussioni](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) o scrivi a [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
