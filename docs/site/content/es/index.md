# Caruspex

Caruspex es un programa de diagnosis gratuito para coches y motos. Funciona en Windows, Linux y macOS, habla 18 idiomas y trabaja con los adaptadores que la gente tiene de verdad: el conector ELM327 barato, un OBDLink, un cable KKL para coches antiguos del grupo Volkswagen, un cable ENET para BMW e interfaces CAN profesionales.

![El resumen con indicadores en vivo](screenshot-overview.png)

{{start}}

## Qué hace

- Lee y borra códigos de avería, los explica con palabras sencillas y te dice si puedes seguir conduciendo.
- Muestra valores en vivo: temperaturas, velocidad, mezcla, presión de turbo, tensión de la batería y muchos más, como cifras y como gráficas.
- Pregunta a todas las unidades de control del coche, no solo al motor, hasta donde lo permitan el coche y el adaptador.
- Revisa un coche usado antes de comprarlo: ¿coincide el VIN, cuadran los kilometrajes, se borraron averías poco antes?
- Muestra el coche como un modelo de cristal en el que las averías y los valores se iluminan donde corresponden.
- Te dice qué hacer a continuación: parar ya, ir pronto al taller o puede esperar.

## Por dónde empezar

1. [Instala Caruspex](install.md) en tu ordenador.
2. Sigue los [primeros pasos](first-steps.md): prueba el coche de demostración y luego conecta el tuyo.
3. Busca tu adaptador en [adaptadores e interfaces](interfaces.md).
4. Lee qué guarda y qué envía Caruspex en [privacidad](privacy.md). En resumen: nada sale de tu ordenador a menos que lo compartas tú.

> Caruspex casi siempre solo lee. Solo escribe después de preguntarte: el borrado de códigos de avería y, con el cable KKL de VAG, el test de actuadores y el ajuste básico de la mariposa (solo por KWP1281). Nunca codifica unidades de control, nunca cambia el kilometraje y nunca toca el inmovilizador.

## Sin instalar

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=es) lee y borra códigos de avería directamente en el navegador, con un adaptador ELM327 por USB o Bluetooth LE. Funciona en Chrome y Edge. Es un prototipo y hasta ahora solo se ha probado con el emulador de Caruspex.
- La [base de datos de códigos de avería](https://senseiissei.github.io/Caruspex/es/dtc/index.html) explica más de 3.400 códigos genéricos, cada uno en su propia página: significado, urgencia, causas habituales y lo que puedes revisar tú mismo.

## Estado real

Caruspex está hecho según las especificaciones y probado contra unidades de control simuladas, gateways falsos y controladores falsos. Comprobado hasta ahora en hardware real: un OBDLink con el chip STN2232, sin coche, y un cable KKL en un Audi A6 C5 (2001), en el que respondieron motor, ABS y airbag. Si pruebas Caruspex en tu coche, envía un [informe de prueba](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): cada informe alarga la lista de coches probados.
