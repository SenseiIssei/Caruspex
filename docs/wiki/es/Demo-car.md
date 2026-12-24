<!-- en: 78ec6ef8 -->
# Coche de demostración

El coche de demostración viene incorporado en Caruspex. Es un adaptador simulado con un coche simulado detrás, así que todas las páginas se pueden probar
sin coche, sin adaptador y sin internet.

## Cómo iniciarlo

- En la app: **Conectar** y después **Coche de demostración**.
- Desde una terminal: `caruspex --demo`, o con la herramienta de línea de comandos `caruspex_cli read --demo`.

## Qué simula

- Un coche de gasolina moderno con CAN que arranca, se calienta al ralentí y después repite un recorrido: acelerar, mantener, frenar, parar.
- Una unidad de control de motor y otra de cambio con averías almacenadas y pendientes, imagen congelada, disponibilidad y pruebas de componentes.
- ABS, airbag, cuadro de instrumentos y climatización, que solo responden por UDS, como en un coche real.
- Borrado: las averías desaparecen y los monitores de disponibilidad empiezan de cero, igual que en la realidad.
- Un camión con cinco unidades de control por SAE J1939.
- Para las páginas KKL y BMW hay coches simulados en la lista de puertos: un Audi A2, un BMW E46 y un BMW E60.

El coche es inventado. Sus averías y valores no dicen nada sobre ningún modelo real.

## Para desarrolladores

| Interruptor | Qué hace |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` o `obdlink-ex` | el adaptador de demostración responde como un OBDLink con sus redes adicionales |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | desenchufa el cable pasado ese tiempo, para ver cómo se ve una conexión perdida |

Una sesión real se puede reproducir del mismo modo, consulta [grabaciones](Reports-and-recordings.md#recordings).
