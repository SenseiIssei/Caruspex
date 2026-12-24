<!-- en: 7be16d1a -->
# Processo di rilascio

Solo io, il maintainer, pubblico le versioni. Questa pagina mostra come, così sai da dove vengono i pacchetti.

1. `bash tools/release.sh <version>` prepara un branch: versione, elenco delle modifiche in tedesco e inglese, tutti i
   controlli, pacchetti, una prova rapida e nuove schermate. Non pubblica nulla.
2. Il branch diventa una pull request come le altre.
3. Dopo il merge faccio il push del tag `v<version>`. Solo un tag avvia il rilascio.
4. La CI compila i pacchetti su Windows, Linux e macOS, installa ciascuno e lo avvia.
5. Il job di rilascio aspetta l'audit delle dipendenze e i sanitizer. Controlla la versione, firma i pacchetti di
   aggiornamento e pubblica tutto con checksum, provenienza della compilazione e distinte dei componenti software.
6. L'app Android viene firmata in un job a parte. L'app per iPhone va su TestFlight.

Le pull request e i fork non vedono mai una chiave di firma.

## Cosa ne ricavano gli utenti

- L'aggiornamento automatico accetta solo pacchetti firmati con una delle due chiavi incorporate nell'app.
- Chiunque può verificare un file, vedi [Aggiornamenti e verifica dei download](Updates-and-verifying-downloads.md).

Gli elenchi delle modifiche di tutte le versioni sono in [changelog](../../changelog), la lista di controllo è in
[docs/cra/release-checklist.md](../cra/release-checklist.md).
