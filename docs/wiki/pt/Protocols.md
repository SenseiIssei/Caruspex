<!-- en: 54cb7eb3 -->
# Protocolos

Você não precisa desta página para usar o Caruspex: ele descobre o protocolo sozinho. Ela é para os curiosos e para os casos
difíceis.

| Protocolo | Usado por | Como o Caruspex o fala |
|---|---|---|
| OBD-II por CAN (ISO 15765-4) | quase todos os carros a partir de 2008 | qualquer adaptador |
| ISO 9141-2, ISO 14230-4 (K-Line) | muitos carros europeus e asiáticos antes de 2008 | ELM327, OBDLink |
| SAE J1850 PWM e VPW | carros Ford e GM antigos | ELM327, OBDLink |
| UDS (ISO 14229) | centrais de carros modernos | qualquer caminho CAN, ENET, DoIP |
| KWP1281 | grupo VW, cerca de 1990 a 2004 | cabo KKL |
| KWP2000 (ISO 14230) | grupo VW e outros, cerca de 2000 a 2008 | cabo KKL |
| VW TP 2.0 | grupo VW por CAN, cerca de 2004 a 2012 | ELM327, OBDLink, interface CAN |
| DS2, BMW-FAST | BMW série E | cabo K+DCAN na posição K-Line |
| HSFZ | BMW e Mini a partir da série F | cabo ENET |
| DoIP (ISO 13400) | muitos carros a partir de cerca de 2016 | cabo de rede |
| SAE J1939 | caminhões e ônibus | ELM327 com esse protocolo, interface CAN |

## Por que alguns são lentos

A K-Line envia cerca de 10.000 bits por segundo, o CAN 500.000. O KWP1281 ainda espera uma resposta a cada byte. Isso é o carro,
não o adaptador.

## Um carro que não pode ser consultado por CAN

Em um Toyota 4Runner de 2003 ou 2004, até uma tentativa por CAN pode perturbar o controle de estabilidade. No app, escolha primeiro
o carro na página **Conectar**; assim o Caruspex deixa o CAN de fora. Na linha de comando, sempre use `--no-can` nele.

Como os protocolos são construídos no código está em [Arquitetura](Architecture.md).
