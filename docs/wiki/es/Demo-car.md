<!-- en: cf380211 -->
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

## El reloj del coche de demostración

Iniciada con `--demo-clock`, la aplicación ejecuta el coche de demostración o una grabación con un reloj que puedes
controlar. Sin la opción, la aplicación funciona como antes. Una instancia iniciada así no ofrece adaptadores reales ni
conexiones de red.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

El vehículo o la grabación se elige con `--demo-vehicle`, `--demo`, `--demo-pack` o `--replay`, o en un archivo de
configuración de inicio indicado con `--demo-config`. Solo ese se ofrece en la página **Conectar**. Permanece en memoria
al desconectar, así que volver a conectar continúa la misma ejecución en el tiempo actual.

La barra de título muestra el tiempo de ejecución. Abre el panel de control del tiempo, que pausa el reloj mientras está
abierto. El panel muestra el preajuste y los ajustes de tiempo y ofrece:

- la velocidad: un campo numérico, los botones 0.25, 0.5, 1, 2 y 10, y **Lo más rápido posible**;
- **Pausar** y **Reanudar**;
- avance rápido de un número de segundos o hasta un tiempo de ejecución, que ejecuta cada evento del camino;
- saltar un número de segundos, que avanza sin ejecutar los eventos intermedios y distorsiona la simulación.

| Opción | Qué hace |
|---|---|
| `--demo-rate <r>` o `--demo-rate max` | la velocidad inicial, o lo más rápido posible |
| `--demo-preset <name>` | uno de `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | cómo marca el simulador el tiempo de sus respuestas |
| `--demo-app-processing real\|encoded\|zero` | tiempo medido, fijo o ninguno para el procesamiento en la aplicación |
| `--demo-idle paced\|skip` | esperar el tiempo de inactividad o pasar directamente al siguiente evento |
| `--demo-start-date <date>` | la fecha del calendario del tiempo de ejecución 0 |
| `--demo-script <file>` | ejecutar comandos del entorno de pruebas en tiempos de ejecución dados |
| `--demo-record-costs <file>` | escribir en un archivo los tiempos de procesamiento medidos, con procesamiento real |
| `--demo-log-scheduling` | escribir el registro de planificación del simulador |
| `--demo-debug-clock-events` | solo para depurar el reloj de la aplicación: enviar cada evento del reloj. Muy ruidoso y genera muchos datos; desactivado de forma predeterminada |
| `--replay-pacing realtime\|fast` | la reproducción inicial de una grabación |

La herramienta de línea de comandos ejecuta los mismos scripts del entorno de pruebas con `caruspex_cli log --demo-clock --demo-script <file>` y registra los costes con `--demo-record-costs <file>`. No tiene ventana y rechaza los comandos de script que controlan el panel de control del tiempo. Si falla un comando del script, la herramienta de línea de comandos se detiene con un error.

Normalmente la aplicación no envía eventos `demo_clock`. La interfaz lee el estado actual del reloj cinco veces por
segundo. Usa `--demo-debug-clock-events`, o `"debug_clock_events": true` en el archivo de configuración de inicio
de `--demo-config`, solo para averiguar por qué el reloj funciona mal. Este modo de depuración es muy ruidoso y
genera muchos datos. Está desactivado de forma predeterminada. La herramienta de línea de comandos acepta el mismo
campo de configuración, pero no escribe eventos del reloj.

Durante la reproducción de una grabación, el mismo panel muestra el número de la pasada. La reproducción en tiempo real
va a velocidad 1, la rápida lo más rápido posible, y se puede elegir cualquier otra velocidad. La grabación no fija el
reloj: sus respuestas se programan en el tiempo de ejecución, y cuando termina una pasada empieza la siguiente.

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

### Arrancar un paquete sin la página

| Línea de comandos | Aplicación | Qué hace |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | carga un paquete integrado o un archivo |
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
- **Límites**: un archivo tiene como máximo 1 MB. Se rechazan los campos desconocidos, los valores que se refieren unos a otros en círculo y las cadenas de más de 16
  valores. Cada error se indica con su lugar, por ejemplo `signals.fuel.then[1].clamp`.
