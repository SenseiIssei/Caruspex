<!-- en: 3b5147e8 -->
# Primo collegamento

Ti servono l'auto, un [adattatore](Choosing-an-adapter.md) e circa cinque minuti. Non hai un'auto a portata di mano? Usa
l'[auto demo](Demo-car.md).

## Passo per passo

1. **Trova la presa.** È raggiungibile dal posto di guida, di solito sotto il cruscotto vicino al piantone dello sterzo. La
   procedura guidata mostra un disegno; per {{sockets}} generazioni di modelli conosce il punto esatto. Il disegno mostra sempre un'auto con il
   volante a sinistra. Se il tuo è a destra, guarda da quel lato.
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
| Bluetooth LE | Cercalo e sceglilo. Niente abbinamento, con due eccezioni: l'OBDLink CX accetta un nuovo dispositivo solo nei primi cinque minuti dopo essere stato inserito, e il [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) chiede sei cifre. |
| Bluetooth classico | Su un computer abbinalo prima nelle impostazioni di sistema, il PIN di solito è `1234` o `0000`. Su un iPhone funziona solo con l'OBDLink MX+, vedi [Telefoni e tablet](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Collegati prima alla rete dell'adattatore. La maggior parte usa l'indirizzo `192.168.0.10` e la porta `35000`, già preimpostati. Lasciali così, allora Caruspex prova anche altri indirizzi noti in questa rete. |
| ENET o DoIP | Collega il cavo, attendi fino a un minuto un indirizzo automatico, scegli **Cavo di rete** e lascia il campo vuoto. |
| ENET con Wi-Fi proprio | Collegati alla sua rete. Su un telefono scegli **ENET via Wi-Fi**, su un computer **Cavo di rete**. Sull'iPhone digita l'indirizzo dell'auto. |
| Interfaccia CAN | Scegli **Interfaccia CAN**, seleziona il dispositivo e 500 kbit/s. [Alcune chiavette](Adapters-and-systems.md#can-sticks-listen-first) prima ascoltano e prendono la velocità in bit dell'auto. |
| Interfaccia CAN con Wi-Fi | Collegati alla sua rete, scegli **Interfaccia CAN via Wi-Fi** e controlla l'indirizzo. La maggior parte usa `192.168.4.1:23`. |
| Cavo KKL | Ha le sue pagine in modalità Esperto, vedi [Auto VW e BMW meno recenti](Older-VW-and-BMW-cars.md). |

Se Caruspex non conosce il nome di un dispositivo Bluetooth, chiede se è il tuo adattatore OBD. Rispondi sì solo se è quello inserito
nella presa. Nell'elenco possono esserci anche lampade e stampanti nelle vicinanze.

## Cosa succede dopo il collegamento

Caruspex legge il VIN e ti dice di che auto si tratta. Se corrispondono più modelli, te lo chiede. L'auto riceve la sua voce
nel [garage](Garage-and-backup.md), anche [senza VIN](Garage-and-backup.md#cars-without-a-vin), e Caruspex ricorda adattatore, porta e protocollo, così la volta dopo va più veloce.

Poi premi **Leggi tutto** nella pagina iniziale. Legge a turno l'auto, i suoi errori e tutte le centraline. Legge soltanto e
non cambia nulla. Se un passaggio non riceve risposta, dopo un po' passa al successivo. Alla fine puoi creare un rapporto di prova, che lascia fuori il VIN e la targa.

## E dopo?

- [Errori e cosa fare](Faults-and-what-to-do.md)
- [Controllo della salute](Health-check.md)
- [Orientarsi nell'app](Finding-your-way-around.md)

## Se non si collega

Caruspex mostra una breve lista di controllo con quello che ha già scoperto. I motivi più comuni sono il quadro spento, un
driver USB mancante e un altro programma che tiene occupato l'adattatore. Altro in
[Risoluzione dei problemi](Troubleshooting.md).
