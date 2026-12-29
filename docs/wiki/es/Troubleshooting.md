<!-- en: de5d4a3d -->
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

- Los adaptadores Bluetooth LE no se emparejan en el sistema, solo se buscan en Caruspex. El OBDLink CX y el
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) piden emparejamiento al conectar.
- El adaptador se conecta pero no responde: cierra las demás aplicaciones OBD. En Android elimina el emparejamiento, vuelve a enchufar el adaptador y
  emparéjalo otra vez.
- Los adaptadores clásicos se emparejan antes en el sistema; el PIN suele ser `1234` o `0000`.
- Un adaptador solo habla con un aparato. Apaga el Bluetooth del móvil que lo usó antes.
- iPhone: empareja primero el OBDLink MX+ en los ajustes del iPhone; necesita la versión de TestFlight. Otros adaptadores con Bluetooth clásico, como el OBDLink LX, no pueden funcionar, consulta
  [Móviles y tabletas](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Conéctate antes a la red del adaptador. Allí es normal que ponga "sin internet".
- La mayoría usa `192.168.0.10:35000`. Si lo dejas como está, Caruspex prueba también otras direcciones conocidas, pero solo en
  la red en la que está tu aparato. Si el tuyo tiene otra, escríbela.
- iPhone: permite el acceso a la red local. Android: quédate en la red aunque no tenga internet.

## El adaptador responde, el coche no

- ¿Contacto puesto? Entonces arranca el motor una vez: algunos coches solo responden así.
- ¿Es de verdad un coche con OBD-II? Consulta [Vehículos y cobertura](Vehicles-and-coverage.md).
- A un clon le puede faltar el protocolo de tu coche. La página **Adaptador** del modo Profesional lo comprueba.
- Los VW, Audi, Seat y Skoda anteriores a 2004 aproximadamente suelen necesitar un [cable KKL](Older-VW-and-BMW-cars.md).
- ¿Está fundido el fusible de la toma de diagnosis o del mechero? Entonces el adaptador tampoco se enciende.

## Un adaptador CAN dice que el bus está en silencio

- ¿Está puesto el contacto? Un coche dormido no envía nada.
- Muchos coches más nuevos no dicen nada en la toma hasta que se les pregunta. Pulsa **Conectar a 500 kbit/s**.
- Si elegiste una velocidad de bits y el coche funciona con la otra, Caruspex no envía nada y dice cuál es la correcta.

## La conexión se corta

- Por Bluetooth y Wi-Fi, Caruspex intenta volver a conectar por sí solo, cada minuto tras los cuatro primeros intentos. Un botón
  lo detiene.
- USB: sin concentrador, otro cable. Bluetooth y Wi-Fi: acerca el ordenador.
- Sube **Paciencia con el adaptador** en los ajustes si el clon es lento.
- Cuando se quita el contacto, muchos coches terminan la conversación. Es normal. Entonces Caruspex pregunta cada vez con menos
  frecuencia y para al cabo de 15 minutos.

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
