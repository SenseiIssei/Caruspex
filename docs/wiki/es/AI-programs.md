<!-- en: 92619711 -->
# Programas de IA

Un programa de IA en tu ordenador puede leer el coche a través de Caruspex. Preguntas con tus propias palabras, por ejemplo
«¿Qué le pasa a mi coche?», la IA elige la consulta y Caruspex hace la lectura. Funciona con todos los programas que hablan el
*Model Context Protocol* (MCP).

**Hasta ahora esto solo se ha probado con el coche de demostración, con grabaciones y con adaptadores simulados, no en un coche real.**

## Antes de empezar

- **Las respuestas van a la IA que elegiste**, con la mayoría de los programas a los servidores de su fabricante. Por eso el VIN
  va acortado y se omiten los números de serie. El garaje no se lee nunca.
- **Solo con el coche aparcado**, nunca mientras conduces.
- **Una IA puede equivocarse.** Caruspex dice lo que se ha medido. Lo que la IA saque de ello es cosa suya. Un código de avería
  nombra un circuito, no la pieza que hay que comprar.

## Cómo configurarlo

1. Necesitas la [herramienta de línea de comandos](Command-line.md) `caruspex_cli`. El instalador de Windows la trae incluida.
2. Añádela en tu programa de IA como servidor local: la ruta completa de `caruspex_cli` como comando y `mcp` como argumento.
   La entrada exacta para cada programa está en [docs/mcp.md](../mcp.md#setting-it-up).
3. Pruébalo sin coche: pide a la IA que se conecte al coche de demostración.

El programa de IA arranca Caruspex por sí mismo y lo vuelve a cerrar. No se abre ningún puerto de red.

## Qué puede hacer la IA

| Puede | Coche necesario |
|---|---|
| explicar un código de avería, encontrar un modelo y su toma, listar los adaptadores | no |
| leer averías, valores en vivo, estado de los monitores, las unidades de control y el chequeo de salud | sí |
| borrar averías de motor y cambio, solo si lo permitiste al arrancar | sí |

No hay codificación, ni prueba de actuadores, ni comandos escritos a mano. Esas herramientas no existen ahí.

## Dejar que lea junto a la app

Cuando Caruspex está abierto y conectado, la IA puede usar esa conexión, también con adaptadores Bluetooth LE, que ella no puede
abrir por sí sola. Actívalo en los [ajustes](Settings.md), en **La IA lee**. Termina cuando cierras Caruspex.

- Ahí la IA solo puede leer. Por esta vía no es posible borrar.
- Lo que tú pulsas tiene preferencia. Puedes minimizar Caruspex o trabajar en otra ventana, la IA sigue leyendo.
- En un coche sin VIN, el modelo que elegiste en Caruspex vale también para la IA.
- La barra de título muestra que está activado y qué se está leyendo. **Lo que ha leído la IA** lista las últimas peticiones.

## Permitirle borrar averías

Sin el argumento `--allow-clear` y una carpeta, la IA no puede borrar nada. Con él, Caruspex guarda primero los códigos en esa
carpeta. Después tu programa de IA muestra una pregunta de Caruspex con los códigos. Solo vale tu sí ahí, y solo una vez. Lee
antes [qué hace el borrado](Faults-and-what-to-do.md#clearing-faults).

## Conviene saber

- Un adaptador atiende a un solo programa a la vez. Desconecta antes la app, o deja que la IA lea junto a ella.
- Un adaptador Wi-Fi en una dirección distinta de `192.168.0.10:35000` hay que permitirlo con `--wifi`.
- **Toyota 4Runner de 2003 y 2004:** añade `--no-can`, consulta
  [Protocolos](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Todos los argumentos y la ayuda ante problemas están en [docs/mcp.md](../mcp.md).
