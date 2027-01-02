<!-- en: 8d2e8137 -->
# Unidades de control

Un coche tiene muchos pequeños ordenadores. Un lector sencillo solo pregunta al motor. La página **Todas las unidades de control** (modo
Profesional) pregunta a todas las que puede alcanzar: ABS, airbag, cuadro de instrumentos, climatización y más.

<img src="../screenshot-ecus.png" alt="Lista de unidades de control con sus averías" width="800">

## Una búsqueda

1. Conecta con el contacto puesto y abre **Todas las unidades de control**.
2. Inicia la búsqueda. Solo lee.
3. Cada unidad muestra su nombre, referencia, versión de software y averías con el tipo de fallo, por ejemplo un cortocircuito.

Caruspex toma la lista de direcciones de la marca detectada. También puedes buscar en todas las direcciones habituales, lo que tarda más. Cada
búsqueda completa se guarda en el [garaje](Garage-and-backup.md) y se compara con la anterior.

## Conviene saber

- **Una unidad que no responde** puede simplemente no estar montada, o estar dormida. Algunas unidades se quedan calladas unos cinco segundos
  después de una pregunta a todas las unidades. Si falta una que debería estar, Caruspex espera y le pregunta una vez más.
- **Tiempo de respuesta y silencio**: cuando una unidad solo respondió al preguntarle otra vez, sus detalles pueden mostrar cuánto
  tiempo estuvo callada y con qué rapidez responde, incluido el tiempo que necesita el adaptador. Este silencio no es una avería.
- **Una unidad que se niega** aparece como "no legible", nunca como "sin averías". El resultado nombra las unidades que no se pudieron leer.
- **Cuando la conexión se corta** durante una búsqueda, las unidades que venían después aparecen como "no preguntada", no como "no montada".
- En los **coches sin CAN**, un ELM327 a menudo solo llega al motor. Las averías del motor, los valores en vivo y la preparación siguen funcionando ahí.
- **Alarma**: algunos coches pueden hacer saltar la alarma cuando se pregunta a cierta unidad. Caruspex deja esa unidad fuera y lo dice.
  Solo se le pregunta si pulsas **Consultar de todos modos**.
- **Redes adicionales**: con un adaptador OBDLink adecuado también se puede preguntar a las unidades de carrocería de Ford (MS-CAN) y
  General Motors (SW-CAN).
- **El borrado** funciona por unidad y solo en las unidades que encontró la última búsqueda. Caruspex pregunta antes.

## Qué camino llega a qué

| Coche | Camino |
|---|---|
| la mayoría de coches desde 2008 aproximadamente | ELM327 u OBDLink por CAN (UDS) |
| VW, Audi, Seat, Skoda, de 2004 a 2012 aproximadamente | VW TP 2.0 por un adaptador o una interfaz CAN |
| VW, Audi, Seat, Skoda, de 1990 a 2004 aproximadamente | OBDLink, cable KKL, consulta [VW y BMW antiguos](Older-VW-and-BMW-cars.md) |
| BMW y Mini a partir de la serie F | cable ENET o ELM327 |
| coches con DoIP, desde 2016 aproximadamente | cable de red; las listas de direcciones todavía son cortas |
| camiones y autobuses | SAE J1939 |

Se conocen por nombre y dirección {{units}} unidades de control de {{unit-families}} familias de marcas. Algunos coches más nuevos no dejan pasar
por su pasarela a nadie más que a las herramientas del propio fabricante. Caruspex no intenta saltarse eso.
