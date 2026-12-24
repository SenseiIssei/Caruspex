<!-- en: ad612b92 -->
# Garaje y copia de seguridad

Cada coche que Caruspex ha visto recibe una entrada en el **Garaje**, reconocido por su VIN. Todo se queda en tu aparato.

## Qué guarda un coche

| Pestaña | Qué contiene |
|---|---|
| Historial | cada revisión con puntuación, averías y cuentakilómetros; un aviso cuando el cuentakilómetros ha bajado |
| Servicio | qué toca y cuándo, por distancia o por tiempo |
| Trayectos | los trayectos del ordenador de a bordo |
| Registro de combustible | los repostajes; dos con el depósito lleno dan el consumo real |
| Búsquedas | las últimas búsquedas de todas las unidades de control y qué ha cambiado entre ellas |
| Pruebas de componentes | cuánto se acercan las pruebas propias del coche a sus límites con el tiempo |
| Nota | lo que quieras recordar |

Los coches antiguos sin VIN en la unidad de control no se pueden volver a reconocer.

## Copia de seguridad

1. **Copia de seguridad del garaje** guarda todo en un archivo JSON.
2. **Cargar copia de seguridad** añade los coches de un archivo así. No borra nada.

Esta es también la forma de llevarte el garaje a otro ordenador. El archivo contiene los VIN completos y tus notas, así que no lo publiques.

**Quitar** elimina un coche con su historial. No se puede deshacer.

## Dónde están los archivos

**Abrir la ubicación de almacenamiento**, en los ajustes, abre la carpeta. El garaje es un solo archivo, `garage.json`. Si no se puede abrir,
por ejemplo porque lo tiene bloqueado un programa de copias de seguridad, Caruspex lo dice y vuelve a intentarlo. Si está dañado, el archivo antiguo se conserva.
