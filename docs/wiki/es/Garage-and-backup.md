<!-- en: 3c0b36cc -->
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
