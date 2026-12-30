<!-- en: c2b7611d -->
# Informar de un problema

## La forma fácil

Pulsa **Informar de un problema** en la barra de título o en los ajustes. Caruspex crea un informe en tu aparato y te muestra el
**texto exacto** antes de que ocurra nada con él. Añade una frase si quieres y elige:

| Vía | Quién ve qué |
|---|---|
| **Informar en GitHub** | el informe es público, con el nombre de tu cuenta |
| **Enviar por correo** | solo lo recibo yo, con tu dirección de correo |
| **Enviar de forma anónima** | solo lo recibo yo, sin tu nombre; el servidor ve tu dirección IP y no la guarda |

También puedes copiarlo o guardarlo. Si no se puede llegar al servidor, el informe espera en tu aparato y sale más tarde. Un informe largo va comprimido, como una sola palabra larga al final. Si aun así es demasiado largo, Caruspex lo copia y dice dónde pegarlo.

| En el informe | Nunca en el informe |
|---|---|
| versión, sistema, idioma | las siete últimos caracteres del VIN |
| el mensaje de error | números de serie y el número del inmovilizador |
| tipo de adaptador y protocolo | direcciones y el nombre del adaptador |
| marca, modelo y año del coche | tus notas del garaje |
| las últimas peticiones al coche con sus respuestas | tu carpeta personal |
| las últimas páginas y botones, y lo que hacía el programa | lo que escribiste en cualquier otro sitio |

## Faltan centralitas o no se conecta

Pulsa **Revisar todo el coche**. El botón está junto al error cuando falla la conexión, en la página de inicio cuando no se encontraron centralitas, en la ventana para informar de un problema y en los ajustes. Pon el contacto, quédate parado y espera unos minutos. Caruspex solo lee: el adaptador, el coche, cada valor una vez, las averías y cada centralita.

Al final hay **un archivo** con todo lo que dijeron el adaptador y el coche, con tiempos. Antes puedes verlo todo; lo que nunca está en un informe tampoco está ahí. **Enviar el archivo** lo envía a mi servidor y muestra un número que puedes indicar en GitHub. Si no funciona: **Guardar y abrir el correo** guarda el archivo, lo muestra en su carpeta y abre un correo para mí: arrastra el archivo dentro. No lo publiques en GitHub, donde cualquiera puede leerlo.

## Qué camino

| Qué | Dónde |
|---|---|
| algo no funciona | [informe de errores](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| funciona, o no, en mi coche | [informe de prueba](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| echo algo en falta | [petición de una función](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| tengo una pregunta | [discusiones](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| un agujero de seguridad | en privado, consulta [Seguridad informática](Security.md) |
| una pregunta, o no tienes cuenta de GitHub | un correo a [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

Alemán e inglés valen los dos.

## Lo que más ayuda

1. La versión de Caruspex y la de tu sistema.
2. Marca, modelo, año y motor del coche.
3. El adaptador, con el nombre que lleva impreso.
4. Qué hiciste, qué esperabas y qué pasó.
5. Una [grabación](Reports-and-recordings.md#recordings) hecha con **Compartir grabación**.

**Todo lo que está en GitHub es público.** No publiques tu VIN completo, tu matrícula ni tu nombre.

Me ocupo de Caruspex yo solo, en mi tiempo libre. Leo todos los informes, pero no puedo prometer cuándo me pondré con ellos.
