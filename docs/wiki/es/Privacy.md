<!-- en: 1b4bbed6 -->
# Privacidad

Caruspex funciona en tu aparato. No hay cuenta, ni nube, ni rastreo.

## Qué se guarda en tu aparato

| Qué | Cuándo |
|---|---|
| Ajustes | siempre |
| Garaje: VIN, revisiones, cuentakilómetros, búsquedas, trayectos, tus notas | después de conectar un coche |
| Datos de calibración: lecturas de los sensores que elegiste, sin fecha, lugar ni VIN | solo si la activas para un coche |
| Grabaciones, archivos CSV, informes | solo cuando los guardas |
| Archivo de registro | solo si lo activas |
| Informes de fallos del programa y de problemas | solo tras un fallo o cuando creas uno |

**Abrir la ubicación de almacenamiento**, en los ajustes, muestra la carpeta, y **Borrar todos los datos** la vacía.

## Qué sale por internet

- **La búsqueda de actualizaciones**, solo después de que digas que sí. Pregunta a GitHub por la versión más nueva. Como con cualquier sitio web, GitHub ve tu
  dirección IP. No se envía nada sobre ti ni sobre el coche.
- Desde la versión 0.42 hay una petición más, y solo si eliges un país para el precio del combustible en el ordenador de viaje. Entonces Caruspex descarga, como máximo una vez al día, un pequeño archivo con los precios medios de todos los países desde su sitio web, alojado en GitHub. El país elegido no se envía. GitHub ve tu dirección IP y la versión de Caruspex.
- **Un informe de problema o el archivo de una revisión completa**, solo cuando pulsas **Enviar de forma anónima** o **Enviar el archivo**. Va a mi servidor en Alemania y allí se borra a los 30 días como máximo; una copia para corregir el fallo, a los 180 días como máximo. El servidor ve tu dirección IP y no la guarda.
- **Nada más por sí solo.** Botones como *Informar en GitHub* solo abren tu navegador.
- **¿Qué era al final?** se queda en tu aparato. Si pulsas **Compartir**, primero ves el texto. Después lo envías de forma anónima a mi servidor, o abres GitHub o tu programa de correo; esas dos vías no son anónimas. No contiene el VIN.
- **[Programas de IA](AI-programs.md)**, solo si configuras uno: Caruspex entrega sus respuestas a ese programa, y la mayoría de
  los programas las envían al fabricante de la IA. El VIN que llevan va acortado.
- Los adaptadores Wi-Fi y los cables de red se quedan en tu red local.
- Desde la versión 0.42, la versión de iPhone de TestFlight también pregunta antes de buscar actualizaciones. Para TestFlight se aplican las reglas de Apple.

## Antes de pasar algo a otra persona

| Archivo | Contiene |
|---|---|
| Informe de prueba | ni VIN ni matrícula |
| Informe de problema | el VIN sin sus siete últimos caracteres, sin números de serie ni direcciones, además de las páginas y botones que usaste |
| Grabación compartida | el VIN sin sus últimas cifras, sin hora del día |
| Informe de diagnóstico, copia de seguridad del garaje, archivo de registro | **el VIN completo** |

La página completa sobre privacidad está en el [sitio web](https://senseiissei.github.io/Caruspex/en/privacy.html).
