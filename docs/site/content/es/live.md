# Valores en vivo

La página **Valores en vivo** (modo profesional) muestra lo que miden los sensores en este momento. En el modo principiante, el **Modo conducción** muestra los valores más importantes en letra grande.

![Valores en vivo](screenshot-live.png)

## Qué hay

- Todos los valores del modo 01 de SAE J1979 hasta el PID C4: 145 PID con más de 300 lecturas, agrupados y con búsqueda. Cuáles ofrece tu coche, te lo dice él mismo.
- Cuentakilómetros, marcha, temperatura del aceite, consumo de combustible, par, presión de turbo, temperaturas de escape, filtro de partículas, AdBlue, NOx y batería híbrida, en la medida en que el coche los indique.
- Una gráfica continua para varios valores a la vez. En ventanas largas (hasta una hora) la gráfica aclara los puntos antiguos, pero conserva cada pico y cada bajada.
- Grabación a CSV.
- La lista de valores que ofrece este coche, en CSV con **Guardar lista de valores** o con `caruspex_cli pids`.
- Valor mínimo, medio y máximo de cada lectura, y **tus propios límites de aviso**: cuando un valor sube o baja más allá de tu límite, aparece un mensaje en todas las páginas, con un tono si lo deseas.
- **Nuevos códigos de avería al momento**: mientras se leen valores, Caruspex pregunta cada 30 segundos por fallos pendientes. Si aparece un código nuevo, sale un mensaje con un tono en todas las páginas, a menudo antes de que se encienda el testigo del motor. De fábrica está desactivado; se activa en **Modo conducción** o en los ajustes, en **Valores en vivo**.
- **Paneles**: tus propios paneles con los valores que te interesan, cada uno como número, indicador redondo, barra o línea del último minuto. Se guardan por coche. Solo se lee lo que está en pantalla.
- **Vista para parabrisas** en el modo de conducción: una imagen reflejada sobre negro que se ve correctamente en el parabrisas cuando el dispositivo está plano sobre el salpicadero.

## Valores del fabricante y propios

- **Baterías de coches eléctricos**: estado de salud, carga, tensiones de celda con su dispersión y temperaturas para Hyundai Kona e Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf y Tesla Model 3 e Y (escuchando en el bus CAN), en la página **Batería del eléctrico**.
- **Valores de OBDb** para unos 640 vehículos más (presión de neumáticos, aceite, cuentakilómetros y más), que se ofrecen solos para el coche detectado.
- **Sesión de diagnóstico extendida**: algunos valores de los diésel del grupo Volkswagen, como la masa de hollín medida y la distancia desde la última regeneración, la unidad de control del motor solo los entrega en su sesión de diagnóstico extendida. En el modo profesional Caruspex pasa el motor a esa sesión mientras se consultan esos valores, solo para leerlos, los marca con **Sesión 03** y después lo devuelve. Se puede desactivar en los ajustes, en **Valores del fabricante**. Si la unidad de control lo rechaza, por ejemplo durante la marcha, el valor indica el motivo.
- **Tus propios valores** en el formato CSV de Torque, muy extendido, ecuaciones incluidas.

![Batería del eléctrico](screenshot-battery.png)

## ¿Qué rapidez?

Cuántos valores por segundo llegan depende del coche y del adaptador. Los coches con CAN responden rápido; los coches con K-Line son lentos por diseño. Un OBDLink permite a Caruspex pedir hasta 24 valores de una vez (consulta [OBDLink y STN](obdlink-stn.md)); una interfaz CAN en bruto es el camino más rápido.

## Grabar y reproducir

Una sesión entera con el coche se puede grabar en un archivo y reproducir más tarde sin el coche, muy útil para buscar averías. Con **Compartir grabación** se puede preparar una grabación para el proyecto sin datos personales, consulta [privacidad](privacy.md).

En la página **Comparar trayectos** se pueden superponer dos trayectos guardados del mismo coche, por ejemplo antes y después de una reparación. Cada valor se compara donde ambos tenían el mismo régimen, velocidad o carga, y las diferencias claras aparecen primero. Sirven las grabaciones, el CSV de los valores en vivo y el CSV de `caruspex_cli log`. Los archivos se quedan en tu ordenador.
