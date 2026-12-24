<!-- en: 54cb7eb3 -->
# Protocolos

No necesitas esta página para usar Caruspex: encuentra el protocolo solo. Es para los curiosos y para los casos difíciles.

| Protocolo | Lo usan | Cómo lo habla Caruspex |
|---|---|---|
| OBD-II por CAN (ISO 15765-4) | casi todos los coches desde 2008 | cualquier adaptador |
| ISO 9141-2, ISO 14230-4 (línea K) | muchos coches europeos y asiáticos anteriores a 2008 | ELM327, OBDLink |
| SAE J1850 PWM y VPW | coches Ford y GM antiguos | ELM327, OBDLink |
| UDS (ISO 14229) | unidades de control de coches modernos | cualquier camino CAN, ENET, DoIP |
| KWP1281 | grupo VW, de 1990 a 2004 aproximadamente | cable KKL |
| KWP2000 (ISO 14230) | grupo VW y otros, de 2000 a 2008 aproximadamente | cable KKL |
| VW TP 2.0 | grupo VW por CAN, de 2004 a 2012 aproximadamente | ELM327, OBDLink, interfaz CAN |
| DS2, BMW-FAST | BMW serie E | cable K+DCAN en posición línea K |
| HSFZ | BMW y Mini a partir de la serie F | cable ENET |
| DoIP (ISO 13400) | muchos coches desde 2016 aproximadamente | cable de red |
| SAE J1939 | camiones y autobuses | ELM327 con este protocolo, interfaz CAN |

## Por qué algunos son lentos

La línea K envía unos 10.000 bits por segundo, el CAN 500.000. KWP1281 incluso espera una respuesta a cada byte suelto. Es cosa
del coche, no del adaptador.

## Un coche al que no hay que preguntar por CAN

En un Toyota 4Runner de 2003 o 2004, incluso un intento por CAN puede alterar el control de estabilidad. En la app, elige primero el coche en
la página **Conectar**; así Caruspex deja fuera el CAN. En la línea de comandos usa siempre `--no-can` con él.

Cómo están construidos los protocolos en el código está en [Arquitectura](Architecture.md).
