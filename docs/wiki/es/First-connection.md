<!-- en: 03184d66 -->
# Primera conexión

Necesitas el coche, un [adaptador](Choosing-an-adapter.md) y unos cinco minutos. ¿No tienes un coche a mano? Usa el
[coche de demostración](Demo-car.md).

## Paso a paso

1. **Encuentra la toma.** Está al alcance del conductor, normalmente bajo el salpicadero, cerca de la columna de dirección. El asistente de
   configuración muestra un dibujo; para {{sockets}} generaciones de modelos conoce el sitio exacto.
2. **Enchufa el adaptador.**
3. **Pon el contacto.** El motor puede estar en marcha, pero no hace falta.
4. En Caruspex abre **Conectar** y pulsa **Buscar adaptadores**. Caruspex muestra lo que ha encontrado por USB y Bluetooth.
5. **Haz clic en tu adaptador.** Caruspex prueba los protocolos del coche uno tras otro.

<img src="../screenshot-connect.png" alt="La página Conectar" width="700">

En el primer arranque, un asistente te guía por los mismos pasos. Cada paso se puede saltar, y el asistente se puede
volver a abrir desde los ajustes y desde la página Conectar.

## Según el tipo de adaptador

| Adaptador | Qué hacer |
|---|---|
| USB | Enchúfalo al ordenador; deja el puerto en automático. |
| Bluetooth LE | Búscalo y elígelo. Sin emparejamiento, salvo el OBDLink CX: solo acepta un aparato nuevo en los primeros cinco minutos después de enchufarlo. |
| Bluetooth clásico | En un ordenador, emparéjalo antes en los ajustes del sistema; el PIN suele ser `1234` o `0000`. |
| Wi-Fi | Conéctate antes a la red del adaptador. La mayoría usa la dirección `192.168.0.10` y el puerto `35000`, que ya vienen puestos. |
| ENET o DoIP | Conecta el cable, espera hasta un minuto a que se asigne una dirección automática, elige **Cable de red** y deja el campo vacío. |
| Interfaz CAN | Elige **Interfaz CAN**, selecciona el dispositivo y 500 kbit/s. |
| Cable KKL | Tiene sus propias páginas en modo Profesional, consulta [VW y BMW antiguos](Older-VW-and-BMW-cars.md). |

## Qué pasa después de conectar

Caruspex lee el VIN y te dice qué coche es. Si encajan varios modelos, pregunta. El coche recibe su entrada en el
[garaje](Garage-and-backup.md), y Caruspex recuerda el adaptador, el puerto y el protocolo, así que la próxima vez va más rápido.

Después pulsa **Leer todo** en la página de inicio. Lee el coche, sus averías y cada unidad de control, una tras otra. Solo
lee y no cambia nada. Al final puedes crear un informe de prueba, que deja fuera el VIN y la matrícula.

## Buenos pasos siguientes

- [Averías y qué hacer](Faults-and-what-to-do.md)
- [Chequeo de salud](Health-check.md)
- [Cómo orientarse](Finding-your-way-around.md)

## Si no conecta

Caruspex muestra una pequeña lista de comprobación con lo que ya ha averiguado. Las causas más habituales son el contacto sin poner, un
controlador USB que falta y otro programa que está ocupando el adaptador. Más en [Solución de problemas](Troubleshooting.md).
