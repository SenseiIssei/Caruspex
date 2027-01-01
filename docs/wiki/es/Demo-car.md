<!-- en: 26a48e48 -->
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

## Paquetes de vehículo

En lugar del coche integrado, la demostración puede cargar un paquete de vehículo. Es un archivo JSON que describe un coche:
protocolo, unidades de control, valores, VIN y averías. Está pensado para quienes prueban Caruspex o desarrollan sobre él.

En la página **Conectar** elige el coche de demostración y después el paquete en la lista de debajo. El campo **Semilla** admite un número o `random`.
La misma semilla repite una ejecución.

| Paquete integrado | Qué es |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, sin VIN, nivel de combustible solo con la petición propia del fabricante |
| `j1850-vpw` | J1850 VPW con VIN y nivel de combustible |
| `iso9141-no-vin` | ISO 9141-2, sin VIN, solo unos pocos valores |
| `can29-two-units` | CAN de 29 bits, dos unidades responden a la misma petición |
| `kwp-fast` | KWP2000 con inicialización rápida |
| `multi-ecu-legacy` | J1850 VPW, las respuestas de dos unidades chocan |
| `refuel-and-disconnect` | se llena el depósito y la conexión se corta, en un momento fijo |
| `intermittent-faults` | averías y silencios que llegan al azar |
| `wrong-fuel-sender` | CAN, un sensor de combustible que marca 75 % con un nivel real de 50 %, con oleaje, y el consumo en 015E |
| `random-drive-car` | CAN, un coche cuya ruta de conducción y física son aleatorias y están escritas como fórmulas |
| `tank-sim-random-van` | J1850 PWM, una furgoneta cuyo depósito y repostajes son aleatorios, con ruido realista; nivel de combustible solo mediante 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, la misma furgoneta con poco ruido |

### Arrancar un paquete sin la página

| Línea de comandos | Aplicación | Qué hace |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | carga un paquete integrado o un archivo |
| `--demo-variant <name>` | | aplica una variante con nombre del paquete (repetible) |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | fija la semilla |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | repara errores pequeños del paquete y los enumera |

### Un paquete a partir de tu propia grabación

`caruspex_cli pack-from-recording <recording> -o <pack.json>` convierte una [grabación](Reports-and-recordings.md#recordings) en un
paquete que responde como el coche grabado.

- El VIN, los números de serie, los códigos de taller y las direcciones se sustituyen por otros inventados. Con `--include-vin` se quedan.
- El resumen muestra cada valor sustituido junto al original. No lo compartas con nadie.
- Un archivo existente solo se sobrescribe con `--force`. La grabación nunca se modifica.

### Escribir un paquete

- Los **valores** pueden ser fijos, seguir el trayecto integrado, o ser una rampa, una curva, escalones, una secuencia o ruido. Una `sequence` avanza
  cada vez que se lee; con `repeat` en false se queda en su último valor.
- Los **eventos** llegan en un momento fijo (`at_s`), tras un número de peticiones (`at_request`) o al azar (`chance_per_request`,
  `rate_per_minute`, limitados por `cooldown_s`, `max_times`, `after_s` y `before_s`). Cortan la conexión, hacen callar a una
  unidad o cambian sus averías.
- **Colisiones**: `collision` hace que una respuesta llegue como `data_error`, `garbled` o `duplicate`.
- **Tras un corte** causado por un evento, al volver a conectar continúa la misma ejecución. Si desconectas tú o eliges otro
  paquete u otra semilla, empieza de nuevo.
- **Repetir una ejecución**: los eventos que van por tiempo pueden caer en otra petición en un ordenador más lento.
- **Notas (`note`)**: cada objeto de un paquete puede tener una cadena `"note"`, un comentario para quien lee el paquete. No se guarda, no cambia nada mientras el paquete se ejecuta, no se muestra en la aplicación y no se traduce. Los demás campos desconocidos se siguen indicando.
- Por convención, las señales intermedias que no forman parte de lo que informa el coche se llaman `tmp_<parte>_...`, donde `<parte>` nombra la parte del paquete a la que pertenecen, como `tmp_trip_`, `tmp_tank_` o `tmp_noise_`, y las señales de cada parte van juntas en el archivo. Una señal intermedia que solo lee una fórmula se inserta en esa fórmula al cargar el paquete.
- En `random-drive-car`, `starts` (arranques del motor hasta ahora) y `litres_used` (combustible usado desde el inicio de la ejecución) están para mirarlos durante las pruebas; nada en el paquete los lee.
- **Límites**: un archivo tiene como máximo 1 MB. Se rechazan los campos desconocidos, los valores que se refieren unos a otros en círculo y las cadenas de más de 16
  valores. Cada error se indica con su lugar, por ejemplo `signals.fuel.then[1].clamp`.
