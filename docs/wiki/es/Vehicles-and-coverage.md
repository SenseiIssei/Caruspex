<!-- en: 13f59ccb -->
# Vehículos y cobertura

## La respuesta corta

- **Los datos del motor y las averías** funcionan en cualquier coche con OBD-II o EOBD: en EE. UU. desde 1996, en Europa gasolina desde 2001 y
  diésel desde 2004.
- **Todas las unidades de control** dependen de la marca y el año, consulta [Unidades de control](Control-units.md#which-way-reaches-what).
- **Los coches antiguos** del grupo VW, desde 1990 aproximadamente, funcionan con un cable KKL.
- **Las motos** a partir de Euro 5 funcionan con un cable adaptador para su conector, **los camiones y autobuses** por SAE J1939.
- Los coches sin toma de diagnosis también están en el catálogo, y Caruspex dice que no hay nada que conectar.

La página **Vehículos** del modo Profesional te dice, para cada modelo, qué toma tiene, dónde está y qué camino funciona. También
comprueba un VIN.

<img src="../screenshot-vehicles.png" alt="Catálogo de vehículos" width="800">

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

[docs/coverage.md](../coverage.md) es una lista en alemán para los responsables del proyecto que `tools/coverage.py` escribe solo. Muestra para
qué parte de las generaciones hay algo: modelo a partir del VIN, dimensiones, códigos de motor, valores de fabricante, unidades
de control, códigos de fabricante y toma. Las columnas *ponderadas* cuentan cada generación según lo frecuente que es en la carretera, así que un coche
común pesa más que uno raro. Debajo hay una lista de huecos, los más útiles primero.

## ¿Falta algo o está mal?

Dímelo con un [informe](Reporting-a-problem.md), o añádelo tú mismo:
[Añadir datos y adaptadores](Adding-data-and-adapters.md).
