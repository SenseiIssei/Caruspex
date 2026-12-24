<!-- en: 9d8f9f58 -->
# VW y BMW antiguos

Estas páginas son para coches anteriores a la diagnosis por CAN. Están en modo Profesional en **Autos antiguos (K-Line)** y usan un
cable con chip serie en lugar de un ELM327. Funcionan en un ordenador, no en un móvil.

## VW, Audi, Seat y Skoda con un cable KKL

Un cable KKL (VAG 409.1) llega a todas las unidades de control de los coches de 1990 a 2004 aproximadamente. Caruspex habla KWP1281 y KWP2000 y
averigua por sí solo cuál usa la unidad.

| Página | Qué hace |
|---|---|
| Primera prueba en el coche | comprueba el cable y el coche paso a paso, solo lee, el mejor sitio para empezar |
| Unidades de control por KKL | búsqueda, averías, bloques de valores medidos |
| Cuerpo de mariposa | ajuste básico de la mariposa |
| Adaptación y pruebas de salidas | lee canales de adaptación, ejecuta la prueba de salidas |

### Preparar el cable

1. Si puedes, usa un cable con un chip FTDI auténtico. Los clones más baratos pierden bytes.
2. En Windows pon el **temporizador de latencia** del puerto en 1 ms: Administrador de dispositivos, Puertos, tu cable, Configuración de puerto, Opciones avanzadas.
3. Enchúfalo directamente al ordenador, sin concentrador USB, y cierra los demás programas de diagnóstico.
4. Pruébalo sin el coche: `caruspex_cli kklcheck --port COM3`

### Qué está limitado, y por qué

- **Ajuste básico** de la mariposa: solo por KWP1281, solo para el motor, solo los bloques 060 y 098. Por KWP2000 y
  TP 2.0 está cerrado, porque no hay ningún método seguro documentado. No lo uses por esos protocolos en versiones anteriores a la 0.32.
- **Prueba de salidas**: solo para el motor (01), el aire acondicionado (08) y la electricidad central (09). Mueve piezas reales, así que está
  cerrada para airbag, frenos, dirección y todo lo demás.
- **Los canales de adaptación** son de solo lectura. Un valor erróneo en el canal equivocado puede dejar un coche inutilizado.

Todo lo que mueve una pieza pregunta antes. Aparca el coche, motor apagado, manos fuera del vano motor.

## BMW serie E por la línea K

Con un **cable K+DCAN** en posición línea K, la página **BMW por K-Line** consulta las unidades de control de los E36 a E90 hasta
marzo de 2007 aproximadamente mediante DS2, KWP2000 y BMW-FAST. Una búsqueda tarda cerca de medio minuto.

- Se muestran las unidades con su identificación y sus averías. BMW no publica textos para estos códigos, así que la mayoría son números sin más.
- El borrado es posible tras una pregunta. Aquí no existen la codificación, la adaptación ni las pruebas de salidas.
- La posición D-CAN del cable no es compatible.

> Esta parte solo se ha probado hasta ahora con coches simulados, no en un BMW real. Un [informe](Reporting-a-problem.md) ayuda.

Para BMW y Mini a partir de la serie F, usa un cable ENET o un ELM327, consulta [Unidades de control](Control-units.md).

Más sobre los cables: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
