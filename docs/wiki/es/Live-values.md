<!-- en: e05103cc -->
# Valores en vivo

## La página

**Valores en vivo** (modo Profesional) muestra lo que miden los sensores ahora mismo. Caruspex pregunta al coche qué valores tiene, así que solo
ves lo que tu coche ofrece.

<img src="../screenshot-live.png" alt="Valores en vivo con un gráfico" width="800">

- Marca valores para dibujarlos en un gráfico; busca o filtra los demás.
- Cada valor tiene su mínimo, media y máximo.
- **Tus propios límites de aviso**: cuando un valor cruza uno, aparece un mensaje en todas las páginas, con sonido si quieres.
- **Guardar los últimos minutos** conserva a posteriori hasta diez minutos, aunque no hubiera ninguna grabación en marcha.
- **Guardar grabación** guarda los valores, **Guardar lista de valores** guarda qué valores ofrece el coche.
- Cuantos menos valores a la vez, más rápidos llegan. Los coches con línea K son lentos por diseño.

## Todos los valores

**Todos los valores** muestra todo lo que entrega tu coche, con nombre, número y unidad, a pantalla completa. El botón está en la página de inicio,
también en el modo principiante. No tienes que elegir nada antes.

- Solo se piden los valores que están en pantalla. Cuando te desplazas, la petición avanza contigo.
- Un valor que el coche no da tres veces seguidas desaparece. La última línea dice cuántos están ocultos, y **Preguntar de nuevo**
  los recupera.

Algunos coches más antiguos dicen que no tienen valores y aun así envían unos pocos. En ese caso Caruspex pide él mismo los habituales. Esta vía todavía
no se ha probado en un coche real.

## Valores del fabricante

Además de los valores estándar hay paquetes para marcas y modelos concretos, por ejemplo temperatura del aceite, presión de los neumáticos o
celdas de la batería. La mayoría vienen del proyecto libre OBDb y se ofrecen solos cuando se reconoce tu coche.

Algunos motores solo entregan ciertos valores en su *sesión de diagnóstico extendida*. En modo Profesional, Caruspex la abre solo para leerlos,
marca esos valores con **Sesión 03** y después vuelve a la normal. Se puede desactivar en los ajustes.

También puedes cargar una lista en el formato CSV de la app Torque. Caruspex solo envía las líneas que **leen**, y solo a
las direcciones de diagnosis habituales. Las demás las deja fuera y dice por qué.

Una lista así puede traer fórmulas con condiciones, textos, sumas y medias, consulta [Equations](../equations.md) (en
inglés). Una tabla de puntos endereza un sensor que mide de forma irregular, por ejemplo el del depósito de combustible. En un
valor que suma o suaviza con el tiempo eliges si continúa desde ahí en la próxima medición de este coche.

El botón junto a un valor así lo ajusta para este coche: desactivarlo del todo, leerlo en cada medición o usarlo como
valor estándar. Si tu coche no da el nivel de combustible por la vía habitual, tu propio valor llena entonces el
mosaico, los paneles y el ordenador de a bordo. Un valor calculado a partir de otros lee esos otros por sí solo.

Una fórmula también puede usar lo que el garaje sabe del coche, por ejemplo `car{TankCapacity}` para el tamaño del depósito. Todos los nombres
están en [Ecuaciones](../equations.md).

## Cuando un sensor marca mal

El indicador de combustible de algunos coches marca medio depósito cuando no lo está. Si sabes qué lectura corresponde a qué cantidad, una tabla de
puntos lo corrige. Caruspex puede recoger esos puntos mientras conduces y repostas. Eso está desactivado hasta que lo activas para el
coche, en [Calibración](Garage-and-backup.md#calibration) en el garaje.

## Paneles

Tus propios instrumentos, hasta seis paneles por coche. Cada valor puede ser un número, un reloj redondo, una barra o una línea de su historial.
Al coche solo se le pide lo que está en pantalla.

## Modo conducción

Valores grandes para verlos de un vistazo. Puede vigilar si aparecen averías nuevas cada 30 segundos y leer los avisos en voz alta con la voz del
aparato. La vista para parabrisas refleja la imagen, para un móvil colocado sobre el salpicadero de noche.

> Prepáralo con el coche aparcado. Un acompañante puede manejarlo, el conductor nunca.

## Más páginas de medición

| Página | Qué hace |
|---|---|
| Ordenador de a bordo | distancia, consumo, coste y estilo de conducción; el trayecto se guarda en el garaje. El combustible y el tamaño del motor se guardan para cada coche |
| Potencia | tiempos de 0 a 100 km/h, de 80 a 120 km/h, de 0 a 60 mph, el cuarto de milla y la frenada, solo en vías cerradas |
| Comparar trayectos | muestra un trayecto guardado con sus valores mínimos y máximos, o superpone dos, por ejemplo antes y después de una reparación. En un solo trayecto puedes dar nombre a un momento con **Marcar punto**, volver a él y guardar los valores de alrededor como archivo |
| Estadísticas | mínimo, media y máximo de la medición en curso |

El consumo que el coche no comunica por sí mismo se calcula a partir de la masa de aire y es solo una estimación.
