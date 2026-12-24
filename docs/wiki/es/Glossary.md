<!-- en: f85ff12c -->
# Glosario

La app también tiene un glosario, en **Conocimiento**.

## Averías

| Palabra | Significado |
|---|---|
| DTC | *Diagnostic trouble code* (código de diagnóstico de avería): un código como P0301. La primera letra indica la zona: P tren motriz, C chasis, B carrocería, U red. |
| Fallo pendiente | Detectado una vez y todavía sin confirmar. El testigo sigue apagado. |
| Fallo permanente | No se puede borrar a mano. El coche lo elimina cuando su propia prueba vuelve a superarse. |
| MIL | *Malfunction indicator lamp* (testigo de averías): la luz del motor. |
| Imagen congelada (freeze frame) | Los valores en el momento en que apareció una avería. |
| Monitores de disponibilidad | Autopruebas de los componentes de emisiones. Tras el borrado vuelven a empezar y necesitan algo de conducción. |
| Ciclo de conducción | Un trayecto en el que el coche puede completar sus autopruebas. |
| Modo 06 | Los resultados de las pruebas de componentes del propio coche, con sus límites. |
| Fallo de encendido | La mezcla de un cilindro no se ha quemado. Un testigo del motor que parpadea avisa de ello, porque puede destrozar el catalizador. |

## Valores

| Palabra | Significado |
|---|---|
| PID | *Parameter ID* (identificador de parámetro): el número de un valor en vivo, por ejemplo 0C para el régimen del motor. |
| STFT, LTFT | *Fuel trim* (corrección de combustible) a corto y a largo plazo: cuánto corrige el motor la mezcla, en porcentaje. |
| Lambda | La proporción entre aire y combustible. 1 es lo ideal en un motor de gasolina. |
| SOC | *State of charge* (estado de carga) de una batería. |
| SOH | *State of health* (estado de salud): lo que queda de la capacidad original de la batería, según la estimación del coche. |

## Coche y red

| Palabra | Significado |
|---|---|
| ECU | *Electronic control unit* (unidad de control electrónica): uno de los muchos pequeños ordenadores de un coche. |
| VIN | *Vehicle identification number* (número de bastidor), de 17 caracteres. |
| OBD-II, EOBD | La norma de diagnosis que todo coche moderno tiene que cumplir, y su versión europea. |
| CAN | La red que conecta las unidades de control. |
| CAN FD | Un CAN más rápido con mensajes más largos. |
| Línea K | Un único hilo, lento, para la diagnosis en coches antiguos. |
| Pasarela | La unidad de control entre la toma de diagnosis y las demás redes. |
| UDS | *Unified Diagnostic Services* (servicios de diagnosis unificados): el idioma de las unidades de control modernas. |
| KWP1281, KWP2000 | Idiomas de diagnosis antiguos, sobre todo del grupo VW. |
| J1939 | La norma de red de camiones y autobuses. |
| DoIP | Diagnosis a través de un cable de red. |

## Adaptadores

| Palabra | Significado |
|---|---|
| ELM327 | El chip, o sus muchas copias, que llevan la mayoría de adaptadores baratos. |
| STN | El chip de los adaptadores OBDLink, que entiende más que un ELM327. |
| Cable KKL | Un cable USB con una línea directa a la línea K, también llamado VAG 409.1. |
| Cable ENET | Un cable de red para BMW y Mini. |
| J2534, PassThru | Una norma para los controladores de interfaces profesionales en Windows. |
| Bluetooth LE | *Low Energy* (bajo consumo): el Bluetooth más nuevo, sin emparejamiento, y el único que un iPhone abre a todas las apps. |

## Taller

| Palabra | Significado |
|---|---|
| Ajuste básico | La unidad de control aprende los topes de una pieza, por ejemplo de la mariposa. |
| Adaptación | Un valor de corrección almacenado en una unidad de control. Esta versión de Caruspex solo lo lee. |
| Prueba de salidas | La unidad de control mueve sus componentes uno tras otro, para que puedas oírlos o verlos. |
| Codificación, flasheo | Cambiar la configuración o el programa de una unidad de control. Esta versión no puede codificar, y Caruspex no flashea nunca. |
