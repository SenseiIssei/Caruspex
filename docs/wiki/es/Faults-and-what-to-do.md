<!-- en: 018936df -->
# Averías y qué hacer

## La memoria de averías

La página **Memoria de averías** lee lo que las unidades de control han almacenado y lo explica con palabras sencillas.

<img src="../screenshot-faults.png" alt="Memoria de averías con explicaciones" width="800">

De cada código ves:

- si está **almacenado**, **pendiente** o es **permanente**, y qué unidad de control lo ha comunicado,
- lo urgente que es, igual en todas las páginas. La avería más urgente está arriba del todo y ya desplegada,
- las causas habituales, lo que puedes comprobar tú mismo y un rango de coste orientativo,
- dónde está la pieza en el coche.

| Tipo | Significado |
|---|---|
| Pendiente | Detectada una vez, todavía sin confirmar. El testigo sigue apagado. |
| Almacenada | Confirmada. El testigo del motor suele estar encendido. |
| Permanente | No se puede borrar a mano. El coche la elimina cuando ha comprobado por sí mismo que la avería ha desaparecido. |

Algunos coches, por ejemplo de Ford, también listan cada código cuya prueba simplemente aún no se ha ejecutado. Eso no son averías, así que Caruspex
los deja fuera.

En frenos, dirección, airbag y ABS, Caruspex no promete que puedas seguir conduciendo. Un código de avería no puede saberlo.

Los códigos de fabricante, como los P1xxx, significan algo distinto en cada marca. Caruspex usa el significado de la marca que ha
detectado. Cuando un significado sale de una sola fuente, lo dice.

## ¿Qué hacer?

Esta página ordena todo lo que Caruspex ha encontrado en tres pasos:

| Paso | Significado |
|---|---|
| **Parar ya** | No sigas conduciendo, apaga el motor, pide ayuda. |
| **Pronto al taller** | Puedes seguir conduciendo, pero haz que lo revisen en las próximas semanas. |
| **Puede esperar** | Hasta la próxima revisión, o se resuelve solo. |

Cada punto dice por qué, cuánto puede costar y qué contarle al taller. La toma de diagnosis no puede saber si el testigo del motor
*parpadea* o si hay encendida una luz de aviso roja, así que dos casillas te lo preguntan.

<img src="../screenshot-todo.png" alt="Qué hacer, ordenado en tres pasos" width="800">

> Un código de avería nombra un síntoma, no siempre la pieza rota. Los frenos, los airbags y la dirección son cosa de manos formadas.

## Borrar averías

Caruspex pregunta antes de borrar y después vuelve a leer la memoria.

- **Borrar no es reparar.** Una avería cuya causa sigue ahí vuelve.
- También reinicia los **monitores de disponibilidad**. Hasta que el coche haya completado varios trayectos, una inspección de emisiones puede salir desfavorable.
- La imagen congelada (freeze frame), que muestra el momento en que apareció la avería, se pierde. Guarda antes un [informe](Reports-and-recordings.md).
- El **borrado persistente** lo intenta varias veces. El número de intentos está en los ajustes.

Una sola unidad de control solo se puede borrar cuando la ha encontrado la última búsqueda, consulta [Unidades de control](Control-units.md).

### ¿Aguanta la reparación?

Tras el borrado, el garaje recuerda los códigos. Después de cada lectura, la página de fallos dice qué ha pasado con ellos: han
vuelto, aún no se han comprobado o de momento no han vuelto. También pregunta **¿Qué era al final?** Eliges la pieza y la
respuesta queda con el coche. Si el código vuelve, ves qué fue la última vez. Si quieres, compartes la respuesta: solo salen
el código, el tipo de coche, la pieza y tu frase. Cuando lo haya contado suficiente gente, Caruspex muestra qué solía ser un
código.

## Camiones

En camiones y autobuses, Caruspex lee las averías activas y las anteriores por SAE J1939, con los testigos que las acompañan.

## El léxico

El **Léxico de códigos de avería** del modo Profesional explica códigos sin coche. Busca por código o por palabra, por ejemplo `P0301` u
"oxygen sensor", y filtra por marca. Los códigos genéricos están también en el
[sitio web](https://senseiissei.github.io/Caruspex/en/dtc/index.html), una página por cada uno.

## Guardar la lista

La lista se puede guardar como CSV, y todo junto como un [informe](Reports-and-recordings.md).
