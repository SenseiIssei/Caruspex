<!-- en: 0c72e126 -->
# Solución de problemas

Prueba primero el [coche de demostración](Demo-car.md). Si funciona, Caruspex está bien y el problema está entre el ordenador y el coche.

## La lista rápida

1. ¿Está **puesto** el contacto? Si no, la mayoría de unidades de control están dormidas.
2. ¿Está el adaptador metido hasta el fondo? ¿Se enciende su luz?
3. ¿Está usando el adaptador otro programa de diagnóstico o una app del móvil? Ciérralo.
4. Desenchufa el adaptador, espera diez segundos y vuelve a enchufarlo.
5. Prueba el otro orden de protocolos en los [ajustes](Settings.md#connection-and-measuring).

## No se encuentra el adaptador

### No aparece ningún puerto

- Algunos cables solo cargan. Prueba con otro.
- Windows: abre el Administrador de dispositivos. El adaptador debería aparecer en **Puertos (COM y LPT)**. Si está en *Otros dispositivos*,
  falta el controlador. Los de FTDI y CH340 suelen instalarse solos; para CP210x y PL2303, consíguelo del fabricante del chip.
- Linux: tu usuario tiene que estar en el grupo `dialout`, consulta [Instalación](Installation.md#linux).

### Bluetooth

- Los adaptadores Bluetooth LE no se emparejan en el sistema, solo se buscan en Caruspex.
- Los adaptadores clásicos se emparejan antes en el sistema; el PIN suele ser `1234` o `0000`.
- Un adaptador solo habla con un aparato. Apaga el Bluetooth del móvil que lo usó antes.
- iPhone: el Bluetooth clásico, y con él el OBDLink MX+ y el LX, no puede funcionar, consulta
  [Móviles y tabletas](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Conéctate antes a la red del adaptador. Allí es normal que ponga "sin internet".
- La mayoría usa `192.168.0.10:35000`, algunos `192.168.4.1:35000`.
- iPhone: permite el acceso a la red local. Android: quédate en la red aunque no tenga internet.

## El adaptador responde, el coche no

- ¿Contacto puesto? Entonces arranca el motor una vez: algunos coches solo responden así.
- ¿Es de verdad un coche con OBD-II? Consulta [Vehículos y cobertura](Vehicles-and-coverage.md).
- A un clon le puede faltar el protocolo de tu coche. La página **Adaptador** del modo Profesional lo comprueba.
- Los VW, Audi, Seat y Skoda anteriores a 2004 aproximadamente suelen necesitar un [cable KKL](Older-VW-and-BMW-cars.md).
- ¿Está fundido el fusible de la toma de diagnosis o del mechero? Entonces el adaptador tampoco se enciende.

## La conexión se corta

- USB: sin concentrador, otro cable. Bluetooth y Wi-Fi: acerca el ordenador.
- Sube **Paciencia con el adaptador** en los ajustes si el clon es lento.
- Cuando se quita el contacto, muchos coches terminan la conversación. Es normal.

## Un cable de red no encuentra nada

- Después de enchufar, espera hasta un minuto a que el ordenador tenga una dirección que empiece por `169.254`.
- Un cortafuegos puede bloquear la búsqueda. Escribe la dirección del coche, o permite Caruspex en la red local.

## Los valores en vivo van lentos o faltan

- Marca menos valores. Los coches con línea K solo alcanzan unos pocos por segundo.
- El coche decide qué valores da. Lo que no está en la lista, no lo ofrece.

## El sistema rechaza el arranque

Windows y macOS avisan porque los paquetes no tienen un certificado de pago. Dónde hacer clic está en
[Instalación](Installation.md#windows).

## Nada ayuda

Haz una grabación e [informa del problema](Reporting-a-problem.md).
