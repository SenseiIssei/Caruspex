<!-- en: 5168727b -->
# Vehículos y cobertura

## La respuesta corta

- **Los datos del motor y las averías** funcionan en cualquier coche con OBD-II o EOBD: en EE. UU. desde 1996, en Europa gasolina desde 2001 y
  diésel desde 2004. Para otros países, mira [Japón, China y Corea](#japan-china-and-korea).
- **Todas las unidades de control** dependen de la marca y el año, consulta [Unidades de control](Control-units.md#which-way-reaches-what).
- **Los coches antiguos** del grupo VW, desde 1990 aproximadamente, funcionan con un cable KKL.
- **Las motos** a partir de Euro 5 funcionan con un cable adaptador para su conector, **los camiones y autobuses** por SAE J1939.
- Los coches sin toma de diagnosis también están en el catálogo, y Caruspex dice que no hay nada que conectar.

La página **Vehículos** del modo Profesional te dice, para cada modelo, qué toma tiene, dónde está y qué camino funciona. También
comprueba un VIN.

<img src="../screenshot-vehicles.png" alt="Catálogo de vehículos" width="800">

## Japón, China y Corea

| Fabricado para | Diagnosis estándar para datos del motor y averías |
|---|---|
| Japón | Modelos nuevos desde octubre de 2008, modelos anteriores aún en producción e importados desde septiembre de 2010. Allí se llama J-OBD II y usa la misma toma y los mismos protocolos. |
| China | Obligatorio desde 2008, para todos los coches de gasolina vendidos desde mediados de 2009. |
| Corea | Coches de gasolina por fases desde 2005 y todos ellos desde 2007, según lo planeó el ministerio de medio ambiente en 2004. |

- **Los coches más antiguos** pueden tener la misma toma y aun así no responder. Probar no cuesta nada: leer no cambia nada en el coche.
- **Los coches fabricados para Japón** tienen un número de bastidor como `NHP10-1234567` en lugar de un VIN de 17 caracteres. La comprobación
  del VIN en la página **Vehículos** reconoce muchos de ellos y da la marca y el modelo. El año del modelo no está en el número.
- **Los coches eléctricos** no están obligados a dar valores estándar. Lo que funciona con ellos está en
  [Batería y coches eléctricos](Battery-and-electric-cars.md).
- **La inspección oficial** usa sus propios aparatos, en Japón desde octubre de 2024 también a través de esta toma. Caruspex no la
  sustituye. El [chequeo de salud](Health-check.md) muestra de antemano si hay averías guardadas. Desenchufa tu adaptador antes de la inspección.
- Hasta ahora nadie ha informado de una prueba con un coche fabricado para uno de estos países. Tu
  [informe de prueba](Tested-cars.md#add-your-car) sería el primero.

## En cifras

| Qué | Cuántos |
|---|---:|
| Marcas | {{brands}} |
| Generaciones de modelos | {{generations}} |
| Generaciones con el sitio exacto de la toma | {{sockets}} |
| Unidades de control conocidas por su nombre | {{units}} |
| Familias de marcas de estas unidades de control | {{unit-families}} |

Las cifras se cuentan a partir del código fuente actual, así que pueden ir un poco por delante de la versión más reciente.

## Estar en el catálogo no es lo mismo que estar probado

| Nivel | Qué significa |
|---|---|
| En el catálogo | Caruspex conoce el modelo, su toma y su protocolo. |
| Datos disponibles | Hay para él direcciones de unidades de control, códigos o valores de fabricante, de fuentes libres. |
| Probado | Alguien probó Caruspex en este coche y lo comunicó, consulta [Coches probados](Tested-cars.md). |

Gran parte de los datos viene de Estados Unidos. Un fabricante puede usar un código de otra manera en un coche para otro mercado.

## Cómo leer la lista de cobertura

[docs/coverage.md](../coverage.md) es una lista en inglés para los responsables del proyecto que `tools/coverage.py` escribe solo. Muestra para
qué parte de las generaciones hay algo: modelo a partir del VIN, dimensiones, códigos de motor, valores de fabricante, unidades
de control, códigos de fabricante y toma. Las columnas *ponderadas* cuentan cada generación según lo frecuente que es en la carretera, así que un coche
común pesa más que uno raro. Debajo hay una lista de huecos, los más útiles primero.

## ¿Falta algo o está mal?

Dímelo con un [informe](Reporting-a-problem.md), o añádelo tú mismo:
[Añadir datos y adaptadores](Adding-data-and-adapters.md).
