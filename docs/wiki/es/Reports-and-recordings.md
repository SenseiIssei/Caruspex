<!-- en: 16e719f9 -->
# Informes y grabaciones

## Informe de diagnóstico

El informe pone sobre el papel el vehículo, el chequeo de salud, las averías, la disponibilidad, la imagen congelada y las pruebas de componentes, para ti o para el taller.

- En la app: desde el garaje mientras el coche está conectado, o al final de una revisión. En un ordenador es un PDF, en un móvil una
  página HTML que cualquier navegador puede mostrar e imprimir.
- Desde una terminal: `caruspex_cli report --port COM5 report.pdf`
- Un código QR puede pasar una versión corta a otro móvil.

El informe contiene el VIN, porque el taller lo necesita. Revísalo antes de pasárselo a alguien.

## Informe de prueba

**Leer todo**, en la página de inicio, termina con **Crear informe de prueba**. Está pensado para el proyecto y deja fuera el VIN
y la matrícula. Primero ves el texto y decides si copiarlo, guardarlo, enviarlo por correo o publicarlo.

## Grabaciones

Una grabación contiene todos los comandos y todas las respuestas de una sesión. Ayuda a encontrar un fallo de Caruspex sin tener tu coche.

1. Abre el registro de abajo y pulsa **Grabar**.
2. Haz lo que quieras grabar y después pulsa **Detener grabación**.
3. **Compartir grabación** crea una copia para otros y muestra lo que se queda en ella.

| Se quita de la copia | Se queda en ella |
|---|---|
| las últimas cifras del VIN, el puerto y la dirección del adaptador, la hora del día | peticiones y respuestas, tipo de adaptador, protocolo, fecha |

Una grabación se puede reproducir en la página **Conectar** o con `--replay <file>`, en la app y en la línea de comandos.

## Valores en CSV

**Valores en vivo** guarda archivos CSV, y `caruspex_cli log` también. **Comparar trayectos** lee ambos.
