<!-- en: 1dedbbbb -->
# Sicurezza informatica

## Segnalare una falla di sicurezza

Per favore **non** in una segnalazione pubblica. Usa il [modulo privato](https://github.com/SenseiIssei/Caruspex/security/advisories/new)
su GitHub. Lo vedo solo io. Vanno bene tedesco e inglese. Cosa scrivere e cosa succede dopo è spiegato nella
[politica di sicurezza](../../SECURITY.md).

I punti deboli di auto o adattatori vanno segnalati ai loro produttori.

## Cosa ti protegge

- Gli aggiornamenti vengono installati solo con una firma valida di una di due chiavi.
- Il programma non apre porte verso la rete e non esegue codice preso da file o da internet.
- Le richieste personali e i comandi digitati passano da un elenco che lascia passare solo le letture.
- Ogni versione può essere [verificata](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Le dipendenze vengono controllate con gli elenchi pubblici delle falle note a ogni loro modifica e ogni settimana.

## Cosa puoi fare tu

- Scarica solo dalla [pagina delle release](https://github.com/SenseiIssei/Caruspex/releases).
- Apri registrazioni, elenchi di valori e modelli 3D solo se vengono da persone di cui ti fidi.
- Stacca l'adattatore quando hai finito. Molti sono aperti a chiunque nelle vicinanze.
- Tieni Caruspex aggiornato. Solo l'ultima versione riceve correzioni.

## Il Cyber Resilience Act

Caruspex è software libero, non monetizzato e fatto da un privato. Secondo la mia lettura di questa legge dell'UE, non è
quindi un prodotto immesso sul mercato, e i suoi obblighi non si applicano. Ne seguo comunque molti. Non c'è marcatura CE né
alcuna promessa di assistenza. Questa non è una consulenza legale.

| Documento | Cosa contiene |
|---|---|
| [Ambito](../cra/scope.md) | perché oggi la legge non si applica |
| [Valutazione dei rischi](../cra/risk-assessment.md) | cosa potrebbe andare storto e cosa si fa al riguardo |
| [Requisiti](../cra/requirements.md) | ogni requisito e dove si trova nel codice |
| [Assistenza](../cra/support.md) | cosa aspettarsi e cosa no |
| [Informazioni per l'utente](../cra/user-information.md) | le informazioni richieste dalla legge |
| [Piano di emergenza](../cra/incident.md) | i passi da fare quando succede qualcosa |
