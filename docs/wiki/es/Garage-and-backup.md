<!-- en: 52865af6 -->
# Garaje y copia de seguridad

Cada coche que Caruspex ha visto recibe una entrada en el **Garaje**, normalmente reconocido por su VIN. Todo se queda en tu aparato.

## Qué guarda un coche

| Pestaña | Qué contiene |
|---|---|
| Historial | cada revisión con puntuación, averías y cuentakilómetros; un aviso cuando el cuentakilómetros ha bajado |
| Servicio | qué toca y cuándo, por distancia o por tiempo; **Para el calendario** guarda las fechas como archivo para tu teléfono u ordenador |
| Trayectos | los trayectos del ordenador de a bordo |
| Registro de combustible | los repostajes; dos con el depósito lleno dan el consumo real |
| Búsquedas | las últimas búsquedas de todas las unidades de control y qué ha cambiado entre ellas |
| Pruebas de componentes | cuánto se acercan las pruebas propias del coche a sus límites con el tiempo |
| Nota | lo que quieras recordar, la capacidad del depósito, y el combustible y la cilindrada que usa el ordenador de a bordo |
| Calibración | curvas de este coche y las mediciones recopiladas para ellas |

## Coches sin VIN

Muchos coches antiguos no dan ningún VIN. Caruspex los reconoce por otras cosas, por ejemplo el número de serie de la unidad de
control del motor. Si no está seguro, pregunta.

- **Añadir coche sin VIN** crea un coche así a mano.
- **Este adaptador permanece fijo en este vehículo** vincula un adaptador a un coche. Ayuda cuando el coche no da ningún dato.
- Si era el coche equivocado, **No es este vehículo: guardar como coche nuevo** lo corrige.
- Elige el modelo en la página de inicio. Los textos de averías y los valores adicionales se guían entonces por él, también la próxima vez.

## Copia de seguridad

1. **Copia de seguridad del garaje** guarda todo en un archivo JSON.
2. **Cargar copia de seguridad** añade los coches de un archivo así. No borra nada, y un coche que está en los dos
   se fusiona. En un coche que ya está en el garaje, se restauran desde la copia de seguridad el tamaño del depósito y su origen, el combustible y la cilindrada. Si alguno difiere, Caruspex muestra los cambios y pregunta antes de reemplazarlos. Al cancelar no se carga nada. Si la copia de seguridad no tiene un valor válido para alguno de ellos, el coche conserva su valor actual y Caruspex te lo indica.

Esta es también la forma de llevarte el garaje a otro ordenador. El archivo contiene los VIN completos y tus notas, así que no lo publiques.

**Quitar** elimina un coche con su historial. No se puede deshacer.

## Dónde están los archivos

**Abrir la ubicación de almacenamiento**, en los ajustes, abre la carpeta. El garaje es un solo archivo, `garage.json`. Si no se puede abrir,
por ejemplo porque lo tiene bloqueado un programa de copias de seguridad, Caruspex lo dice y vuelve a intentarlo. Si está dañado, no se sobrescribe,
y se conservan las tres últimas copias.

## Calibración

Algunos sensores miden algo relacionado con el valor que quieres ver, y una curva convierte uno en otro: la posición del flotador del aforador en el combustible del depósito, la tensión de la batería en la carga restante, o la tensión de un sensor de temperatura en la temperatura. `INTERP(expr:'name')` en una ecuación lee esa curva de una tabla con nombre del coche, cuyos puntos de otro modo hay que escribir a mano en `garage.json`.

La pestaña **Calibración** de un coche recopila las mediciones con las que se puede determinar esa curva. Cada coche puede tener varias curvas, guardadas en `calibration/<car>/<curve>/` junto a `garage.json`.

- **Curvas.** Añade una curva a partir de una plantilla (nivel de combustible, carga de la batería, temperatura o presión, sensor propio) y cambia sus ajustes: el nombre de la tabla, el sensor del eje x con su solicitud, paquete y cabecera, la unidad de salida, si la curva sube o baja, un rango fiable opcional para sensores con zonas muertas, un sensor de flujo opcional cuyas lecturas se suman a lo largo del tiempo (tasa de combustible o corriente de la batería), una capacidad opcional como el tamaño del depósito, y qué modos de registro usa la curva. La plantilla de nivel de combustible toma la fuente del nivel de combustible y el tamaño del depósito del coche. No se permite cambiar los sensores de una curva que ya tiene mediciones, para no mezclar datos de sensores distintos; crea otra curva en su lugar.
- **Recopilación de datos.** La recopilación durante la conducción y guardar los valores brutos están desactivadas hasta que las actives para una curva. La línea de estado dice si se están recopilando datos, y la pestaña muestra cuánto del almacenamiento de 8 MiB del coche está usado. Cuando el almacenamiento está lleno, la recopilación se pausa y la pestaña ofrece eliminar las mediciones de una curva.
- **Registro manual.** Pasos medidos guiados: inicia una sesión, espera a que el valor sea estable, toma el valor inicial, añade una cantidad medida, como los litros del surtidor, y registra el siguiente valor estable, tantas veces como haga falta. Puntos de referencia: espera a que el valor sea estable e introduce el valor real conocido. Ambos funcionan aunque la recopilación durante la conducción esté desactivada. Necesitan que el coche seleccionado esté conectado.
- **Datos recopilados.** Las mediciones se listan por tipo: trayectos, paradas estabilizadas, pasos medidos y puntos de referencia. Cada una se puede excluir, volver a incluir o eliminar. Los datos de una curva se pueden exportar como JSON o JSONL, lo que basta para determinar tú mismo una curva e introducirla como tabla.

Durante la conducción, el recopilador registra la lectura del sensor antes de aplicar cualquier curva, guarda segmentos cortos de conducción en movimiento y, por separado, las paradas en las que la lectura se estabilizó. Las mediciones guardadas no tienen fecha, posición ni VIN. Las conexiones de demostración y reproducción nunca leen ni escriben los datos de calibración de un coche. **Borrar todos los datos** también borra los datos de calibración.

La recopilación se ejecuta en segundo plano dentro de la aplicación siempre que el coche está conectado, sin importar qué página esté abierta. En Android, Caruspex también inicia un servicio en primer plano con una notificación silenciosa permanente mientras la recopilación está activa, para seguir recopilando al cambiar de aplicación o apagar la pantalla; el servicio se detiene al desconectar o desactivar la recopilación. Android 13 y posteriores piden una vez el permiso de notificaciones para mostrar la notificación permanente. Un ordenador de viaje iniciado mantiene el servicio en marcha de la misma manera, y el servicio sigue activo mientras la recopilación o el ordenador de viaje lo necesiten. El ajuste **Seguir funcionando en segundo plano** controla el servicio y está activado de forma predeterminada.

## Reserva por debajo de vacío

El indicador marca vacío antes de que el depósito lo esté. Caruspex recuerda la mayor cantidad que llegó a salir después. Ambos valores están en la pestaña de notas del coche, y una copia de seguridad los incluye. Después de cambiar la lectura del indicador en vacío o la fuente del nivel de combustible, comprueba si la reserva sigue siendo correcta.

No es una garantía. El coche puede pararse antes, y una bomba de combustible que funciona en seco se estropea. Reposta a tiempo.
