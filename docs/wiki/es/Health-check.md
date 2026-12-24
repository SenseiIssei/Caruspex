<!-- en: e7c0706c -->
# Chequeo de salud

Un botón, una medición corta y una puntuación de 0 a 100. Cada punto perdido tiene su explicación.

<img src="../screenshot-health.png" alt="Resultado de un chequeo de salud" width="800">

## Cómo se hace

1. Conecta y arranca el motor. Con el motor caliente se obtiene el mejor resultado.
2. Abre **Chequeo de salud**, elige 15, 30 o 90 segundos e inícialo.
3. Lee los hallazgos de arriba abajo: los peores van primero.

## Qué se comprueba

Códigos de avería y testigo del motor, disponibilidad, mezcla de combustible, sondas lambda, fallos de encendido, refrigeración y otras temperaturas, la
alimentación de 12 V, las pruebas de componentes del propio coche (modo 06) y cuánto ha circulado el coche desde que se borró la memoria o con el
testigo encendido. Los camiones tienen sus propias comprobaciones.

Lo que el coche no ha respondido aparece aparte. El resultado nunca pretende saber más de lo que ha dicho el coche.

## Cómo se calcula la puntuación

Empieza en 100. Cada aviso leve resta 3 puntos, cada advertencia 12 y cada hallazgo grave 30. Con una advertencia, la puntuación nunca
supera 84; con un hallazgo grave, nunca supera 49, para que un gran problema no pueda esconderse detrás de muchos buenos resultados. Si el coche
no responde a ninguna de las comprobaciones, no hay puntuación.

## Las comprobaciones individuales

Dos páginas del modo Profesional muestran los detalles:

- **Revisiones y emisiones**: los monitores de disponibilidad desde el borrado y en este trayecto, cómo completar los que faltan, y la
  imagen congelada. La inspección técnica exige que los monitores estén completos.
- **Supervisión de componentes**: los resultados de las pruebas propias del coche con el valor medido y sus límites, no solo superado o
  no superado. Se guardan en el [garaje](Garage-and-backup.md), y a partir del tercer resultado Caruspex muestra si un valor se
  dirige a su límite.

**Revisiones y emisiones** tiene además un campo para escribir comandos del adaptador, como `ATI` o `0100`. Solo se permite lo que lee o configura
el adaptador.
