# Privacidad

Caruspex funciona en tu ordenador. No tiene cuenta, ni nube, ni seguimiento.

## Qué se guarda

Todo se queda en tu ordenador:

| Qué | Cuándo | Dónde |
|---|---|---|
| Ajustes | siempre | la carpeta de ajustes de tu sistema (el botón **Abrir la ubicación de almacenamiento** de los ajustes la muestra) |
| Garaje: VIN, coche, revisiones, lecturas del cuentakilómetros, las diez últimas búsquedas de todas las centralitas (números de pieza, versiones de software, códigos de avería), los últimos veinte resultados de las pruebas de componentes (modo 06), la última conexión que funcionó, lo que distingue a los coches sin VIN (número de serie y software de las centralitas), los adaptadores asignados a un coche | tras conectar un coche | junto a los ajustes, en la carpeta de datos de Caruspex |
| Lo que Caruspex ha escrito en un coche (por ahora solo en el de demostración): hora, VIN, número de pieza de la unidad de control, valor antiguo y nuevo, códigos de avería antes y después | solo cuando haces escribir algo | la carpeta `writes` junto al garaje |
| Grabaciones y archivos CSV | solo cuando tú las inicias | donde las guardes |
| Los últimos minutos de los valores en vivo, diez como máximo | mientras mides valores en vivo | solo en la memoria, hasta conectar el siguiente coche o cerrar Caruspex |
| Archivo de calendario con las fechas de mantenimiento: nombre del coche, servicios con sus notas, sin el VIN | solo cuando lo guardas | donde lo guardes |
| Archivo de registro | solo si lo activas en los ajustes | la ruta que elijas |
| Informes de fallos | solo si Caruspex se cuelga | la carpeta `crash-reports` junto al garaje |
| Informes de problemas | solo si un informe tiene que esperar a tener internet, y los números de los informes enviados | la carpeta `problem-reports` junto al garaje |
| Valores en vivo propios | solo si importas una lista | `custom_pids.csv`, `kept_values.json`, junto a los ajustes |
| Informes de prueba de la primera prueba KKL | solo cuando guardas uno | la carpeta `test-reports` dentro de la carpeta de ajustes; el VIN y el número del inmovilizador se acortan salvo que marques la casilla |
| Datos de calibración de un sensor | solo si añades una curva en el garaje | la carpeta `calibration` junto a `garage.json`, sin fecha, posición ni VIN |

Puedes borrar cualquiera de estos archivos cuando quieras. En el teléfono, la copia de seguridad del sistema (Google, iCloud) puede contener una copia.

## Qué se envía

En cada instalación, también tras actualizar desde una versión anterior, Caruspex pregunta una vez si debe buscar actualizaciones. Solo después de un sí pregunta a GitHub si hay una versión más nueva, al arrancar y cada seis horas mientras está en marcha. Con ello no se envía nada sobre ti ni sobre el coche. Sin un sí no se envía ninguna petición a GitHub. Puedes cambiarlo en cualquier momento en los ajustes, en **Ventana e idioma**. Aparte de eso, Caruspex solo se conecta a internet cuando envías un informe de problema o el archivo de una revisión completa (véase más abajo). La comunicación con un adaptador Wi-Fi, un cable ENET o un coche DoIP se queda en tu red local.

Desde la versión 0.42 hay una petición más, y solo si eliges un país para el precio del combustible en el ordenador de viaje. Entonces Caruspex descarga, como máximo una vez al día, un pequeño archivo con los precios medios de todos los países desde su sitio web, alojado en GitHub. El país elegido no se envía. GitHub ve tu dirección IP y la versión de Caruspex.

Solo las versiones publicadas en GitHub buscan actualizaciones; una copia que compiles tú nunca lo hace. Cuando Caruspex busca o descarga una actualización, GitHub ve, como en cualquier descarga, la dirección IP del ordenador y la versión de Caruspex; Caruspex no envía ni guarda nada más, y nadie más, tampoco el proyecto, lo ve. Para ello rige la declaración de privacidad de GitHub. Las actualizaciones se descargan solo de las versiones del repositorio de Caruspex. Botones como **Informar en GitHub** solo abren tu navegador; lo que publiques allí lo decides tú. Si se instala desde F-Droid, Caruspex no pregunta y nunca busca actualizaciones: las trae F-Droid.

## iPhone y iPad

Caruspex pide Bluetooth para llegar a un adaptador Bluetooth LE y la red local para llegar a un adaptador wifi. Nunca pide tu ubicación. Desde la versión 0.42, la versión de TestFlight pregunta una vez si puede buscar versiones nuevas en GitHub, como se describe arriba. Por lo demás, la aplicación solo se conecta a internet cuando envías un informe de problema o el archivo de una revisión completa; las versiones nuevas llegan a través de Apple. Si instalas una versión de prueba con TestFlight, Apple transmite al proyecto los informes de fallos, las cifras de uso y los comentarios que envías. Para ello se aplica la política de privacidad de Apple.

## Android

Hasta Android 11 el sistema solo deja que una aplicación encuentre adaptadores Bluetooth LE con el permiso de ubicación. Caruspex lo pide solo por eso y nunca lee tu ubicación. Desde Android 12 pide en su lugar el permiso de Bluetooth, marcado como no usado nunca para la ubicación. Si un adaptador Bluetooth clásico rechaza la conexión, Caruspex mira si la aplicación Torque está instalada, porque puede tener ocupado el adaptador. Solo sirve para mostrar una indicación en la pantalla.

## Informes de problemas solo si tú quieres

Si algo no funciona o Caruspex se cuelga, **Informar de un problema** crea un informe en tu ordenador: versión, sistema, idioma, la página abierta, el error, el tipo de adaptador y si está conectado, cuántas centralitas y códigos se encontraron, el protocolo, la marca, el modelo y el año del coche, y las últimas consultas al coche con sus respuestas. También dice qué páginas abriste, qué botones pulsaste y qué estaba haciendo el programa, con tiempos, pero nunca lo que escribiste. Se recortan los siete últimos caracteres del VIN, los números de serie, el número del inmovilizador, las direcciones, el nombre del adaptador, tus notas del garaje y tu carpeta personal. **¿Qué se envía?** muestra el texto exacto. Puedes copiarlo, guardarlo o informar en GitHub, donde es público. En Android, el iPhone y el Mac también indica si Caruspex puede usar Bluetooth. De un dispositivo Bluetooth LE figuran además los números técnicos de sus servicios, sin su nombre ni su dirección. También puedes enviarlo por correo; entonces el proyecto ve tu dirección de correo. En GitHub aparece junto a él el nombre de tu cuenta.

**Revisar todo el coche** lo lee todo una vez y anota cada petición al adaptador y al coche con su respuesta y su tiempo, también cuando el registro está desactivado. Con eso Caruspex crea un archivo: ese registro y un informe como el anterior, con los códigos de avería. Se quitan los mismos datos. La ventana muestra lo que contiene, y no va a ninguna parte si no pulsas **Enviar el archivo** o lo guardas y lo pasas tú. El registro sin limpiar se borra en cuanto el archivo está listo, y el archivo al cerrar la ventana. En tu dispositivo solo queda lo que hayas guardado.

**Enviar de forma anónima** y **Enviar el archivo** envían el informe o el archivo al servidor del proyecto, y solo cuando los pulsas. El servidor lo gestiona el desarrollador de Caruspex (SenseiIssei, dev@senseiissei.dev) y está en IONOS SE, en Alemania. Los informes y archivos se guardan allí 30 días como máximo y después se borran. Para corregir un fallo, una copia puede llegar al ordenador del proyecto; también se borra a los 180 días como máximo. La transmisión va cifrada. Durante ella el servidor ve tu dirección IP, la mantiene unos minutos en la memoria como protección contra avalanchas de peticiones y no la anota en ningún sitio. Si el envío no funciona en ese momento, el informe espera en tu dispositivo 30 días como máximo y sale en cuanto sea posible; hasta entonces puedes borrarlo en los ajustes, en **Mis informes**. Un archivo no espera. Tu dirección de correo solo está en el informe si la escribes tú porque quieres una respuesta; entonces el informe ya no es anónimo.

Después de una reparación, Caruspex pregunta qué era. La respuesta queda en tu dispositivo. Si pulsas **Compartir**, la ventana muestra el texto antes de que salga nada: el código de fallo, el tipo de coche, la pieza y la frase que escribiste. Puedes enviarlo de forma anónima al servidor indicado arriba, o abrir GitHub en el navegador o un correo; nada se envía por sí solo.

## Responsable y tus derechos

El responsable de los datos que llegan al proyecto es:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex es un proyecto personal de un particular, no una empresa.

**Base jurídica:** Trato los informes y archivos con tu consentimiento (art. 6, apdo. 1, letra a del RGPD), que das al pulsar el botón. Que el servidor mantenga la dirección IP un momento en la memoria se basa en el interés legítimo de protegerlo contra una avalancha de peticiones (art. 6, apdo. 1, letra f del RGPD). No tienes que enviar nada; Caruspex funciona también sin ello.

**Tus derechos:** Puedes pedir acceso a tus datos, hacer que se rectifiquen, se borren o se limite su tratamiento, recibirlos en un formato habitual y oponerte al tratamiento. Puedes retirar tu consentimiento en cualquier momento para el futuro. Para ello, escribe a la dirección de arriba e indica el número de tu informe. Sin el número, un informe anónimo no se puede asociar a nadie.

**Reclamación:** Puedes presentar una reclamación ante una autoridad de protección de datos, por ejemplo la de tu lugar de residencia.

## Programas de IA (servidor MCP)

A partir de la versión 0.33, la herramienta de línea de comandos `caruspex_cli` puede servir como servidor MCP a programas de IA como Claude Desktop. Solo funciona si tú mismo la añades allí. Caruspex sigue sin enviar nada a internet, pero entrega sus respuestas al programa de IA, y la mayoría de estos programas las pasan al proveedor de la IA.

Esas respuestas contienen códigos de avería, valores en vivo, marca, modelo y año del coche, números de pieza y un VIN acortado. El VIN completo y los números de serie solo aparecen si inicias el servidor con `--full-ids`. El garaje no se lee nunca. Lo que el proveedor de la IA hace con las respuestas está en su propia política de privacidad.

La aplicación puede prestar su conexión a este servidor, pero solo si activas **La IA lee** en los ajustes, y solo hasta que cierres Caruspex. Entonces las mismas respuestas van a la IA, siempre con el VIN acortado, incluso con `--full-ids`. Una señal en la barra de título muestra que está activo y qué se está leyendo. Las últimas 20 consultas solo están en la memoria.

## Compartir grabaciones sin datos personales

Las grabaciones de coches reales ayudan a que Caruspex funcione mejor en más coches. **Compartir grabación** prepara una copia y te muestra exactamente qué se queda y qué se va:

- **Se quita**: los últimos dígitos del VIN (en todo el archivo), el nombre del puerto y la dirección Bluetooth o de red del adaptador, la hora del día, los números de serie y códigos de taller, y los números del inmovilizador y del adaptador.
- **Nunca en una grabación**: tu ubicación y tus datos de usuario.
- **Se queda**: las peticiones y respuestas, el tipo de adaptador, el protocolo y la fecha. Si un fabricante guarda un número de serie en un lugar propio, puede seguir apareciendo en una respuesta.

El archivo se queda en tu ordenador hasta que lo guardes y lo adjuntes tú mismo a una incidencia de GitHub. No se sube nada automáticamente.

## El programa de pruebas

El [formulario del informe de prueba](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pide el coche, el año, el motor y el adaptador. Solo pide un VIN abreviado; nunca publiques el VIN completo, tu matrícula ni tu nombre.

## Caruspex Web

Caruspex Web funciona por completo en el navegador. La página solo carga sus propios archivos desde GitHub Pages; como en cualquier sitio web, GitHub ve la dirección IP. El adaptador solo habla con la pestaña abierta, los códigos de avería no se envían a ningún sitio y no se guarda nada después de la visita: sin cuenta, sin cookies, sin recuento. La política de seguridad de la página bloquea las conexiones a cualquier otra dirección. Los códigos de avería solo se borran después de confirmarlo.
