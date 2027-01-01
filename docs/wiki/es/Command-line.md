<!-- en: cfdd6d38 -->
# Línea de comandos

`caruspex_cli` hace sin ventana lo que la app hace con ella: para scripts, servidores y gente a la que le gusta la terminal. Viene
con el instalador de Windows y como archivo aparte para Windows, Linux y macOS.

## Primeros ejemplos

```bash
# Sin coche
caruspex_cli read --demo

# Buscar el puerto y luego leer averías y disponibilidad
caruspex_cli ports
caruspex_cli read --port COM5

# Un adaptador Wi-Fi, y un BMW con un cable de red
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Un informe en PDF, en alemán
caruspex_cli report --port COM5 --lang de report.pdf
```

En Linux un puerto se llama `/dev/ttyUSB0`, en macOS `/dev/cu.usbserial-...`.

## Más ejemplos

```bash
# Valores en vivo como CSV: régimen del motor, velocidad y refrigerante, dos veces por segundo durante un minuto
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Para otros programas
caruspex_cli read --port COM5 --json

# Probar un cable KKL sin el coche y después buscar en un Volkswagen antiguo
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Valores del fabricante para un modelo
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Grabar una sesión y reproducirla más tarde
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Convertir una grabación en un coche para la demostración
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Un informe de problema, o el texto de un issue que lo contiene
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Un camión
caruspex_cli j1939 --port COM5
```

## Todos los comandos y opciones

Esta es la salida de `caruspex_cli help`:

```text
{{cli-usage}}
```

## Conviene saber

- `clear`, y `j1939 --clear`, borran la memoria de averías solo después de que respondas `y`. `--yes` omite la pregunta, para scripts. Lee antes
  [qué hace el borrado](Faults-and-what-to-do.md#clearing-faults). Todos los demás comandos solo leen; con
  `mcp` hay que permitir antes el borrado.
- `caruspex_cli mcp` está pensado para [programas de IA](AI-programs.md). En un terminal solo se queda esperando.
- `ecus --json` da `null` con un motivo en `status` y `misfires` cuando no se pudieron leer.
- `-v` oculta el VIN, los números de serie y las direcciones, así puedes publicar sus líneas. Con `--include-vin` lo muestra todo.
- `log` nunca sobrescribe un archivo existente.
- Con `--json` o CSV en la salida estándar, las líneas de `-v` van a la salida de error.
- `--did` necesita `--ids`, y `--groups` necesita `--address`.

## Códigos de salida

| Código | Significado |
|---|---|
| 0 | todo ha funcionado |
| 1 | comando u opción incorrectos, o el archivo para `log` ya existe |
| 2 | no se ha podido abrir el puerto o la conexión |
| 3 | el adaptador o la unidad de control no responde, o una búsqueda no pudo preguntar a todas las unidades |
| 4 | el coche no ha respondido a esta pregunta |
| 5 | `log` ha terminado porque se perdió la conexión, o no se pudo escribir el informe |

## Opciones de la app

La app también tiene opciones. `caruspex --help` las muestra.

| Opción | Qué hace |
|---|---|
| `--demo` | conectar con el coche de demostración |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | conectar al arrancar |
| `--replay <file.jsonl>` | reproducir una grabación |
| `--report <file>` | escribir un informe después de conectar y salir |
| `--page <name>` | abrir esta página, por ejemplo `faults` o `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | solo para esta ejecución |
| `--shot <file.png>`, `--size <WxH>` | guardar una imagen de la ventana y salir |
