<!-- en: 03184d66 -->
# Primo collegamento

Ti servono l'auto, un [adattatore](Choosing-an-adapter.md) e circa cinque minuti. Non hai un'auto a portata di mano? Usa
l'[auto demo](Demo-car.md).

## Passo per passo

1. **Trova la presa.** È raggiungibile dal posto di guida, di solito sotto il cruscotto vicino al piantone dello sterzo. La
   procedura guidata mostra un disegno; per {{sockets}} generazioni di modelli conosce il punto esatto.
2. **Inserisci l'adattatore.**
3. **Accendi il quadro.** Il motore può essere in moto, ma non è necessario.
4. In Caruspex apri **Connetti** e premi **Cerca adattatori**. Caruspex elenca quello che ha trovato su USB e Bluetooth.
5. **Clicca sul tuo adattatore.** Caruspex prova uno dopo l'altro i protocolli dell'auto.

<img src="../screenshot-connect.png" alt="La pagina Connetti" width="700">

Al primissimo avvio una procedura guidata ti accompagna negli stessi passi. Ogni passo si può saltare, e la procedura si può
riaprire dalle impostazioni e dalla pagina Connetti.

## In base al tipo di adattatore

| Adattatore | Cosa fare |
|---|---|
| USB | Inseriscilo nel computer; lascia la porta su automatico. |
| Bluetooth LE | Cercalo e sceglilo. Niente abbinamento, tranne per l'OBDLink CX: accetta un nuovo dispositivo solo nei primi cinque minuti dopo essere stato inserito. |
| Bluetooth classico | Su un computer abbinalo prima nelle impostazioni di sistema, il PIN di solito è `1234` o `0000`. |
| Wi-Fi | Collegati prima alla rete dell'adattatore. La maggior parte usa l'indirizzo `192.168.0.10` e la porta `35000`, già preimpostati. |
| ENET o DoIP | Collega il cavo, attendi fino a un minuto un indirizzo automatico, scegli **Cavo di rete** e lascia il campo vuoto. |
| Interfaccia CAN | Scegli **Interfaccia CAN**, seleziona il dispositivo e 500 kbit/s. |
| Cavo KKL | Ha le sue pagine in modalità Esperto, vedi [Auto VW e BMW meno recenti](Older-VW-and-BMW-cars.md). |

## Cosa succede dopo il collegamento

Caruspex legge il VIN e ti dice di che auto si tratta. Se corrispondono più modelli, te lo chiede. L'auto riceve la sua voce
nel [garage](Garage-and-backup.md), e Caruspex ricorda adattatore, porta e protocollo, così la volta dopo va più veloce.

Poi premi **Leggi tutto** nella pagina iniziale. Legge a turno l'auto, i suoi errori e tutte le centraline. Legge soltanto e
non cambia nulla. Alla fine puoi creare un rapporto di prova, che lascia fuori il VIN e la targa.

## E dopo?

- [Errori e cosa fare](Faults-and-what-to-do.md)
- [Controllo della salute](Health-check.md)
- [Orientarsi nell'app](Finding-your-way-around.md)

## Se non si collega

Caruspex mostra una breve lista di controllo con quello che ha già scoperto. I motivi più comuni sono il quadro spento, un
driver USB mancante e un altro programma che tiene occupato l'adattatore. Altro in
[Risoluzione dei problemi](Troubleshooting.md).
