<!-- en: f85ff12c -->
# Glossário

O app também tem um glossário, em **Conhecimento**.

## Falhas

| Termo | Significado |
|---|---|
| DTC | *Diagnostic trouble code* (código de falha de diagnóstico): um código como P0301. A primeira letra indica a área: P trem de força, C chassi, B carroceria, U rede. |
| Falha pendente | Vista uma vez e ainda não confirmada. A luz continua apagada. |
| Falha permanente | Não pode ser apagada manualmente. O carro a remove quando o próprio teste volta a passar. |
| MIL | *Malfunction indicator lamp* (luz indicadora de mau funcionamento): a luz do motor. |
| Freeze frame | Os valores no momento em que uma falha apareceu. |
| Monitores de prontidão | Autotestes das peças de emissões. Depois de apagar, eles recomeçam e precisam de um tempo rodando. |
| Ciclo de condução | Um percurso no qual o carro consegue completar seus autotestes. |
| Modo 06 | Os resultados dos testes de componentes do próprio carro, com limites. |
| Falha de ignição | A mistura em um cilindro não queimou. A luz do motor piscando avisa disso, porque pode destruir o catalisador. |

## Valores

| Termo | Significado |
|---|---|
| PID | *Parameter ID* (identificador de parâmetro): o número de um valor ao vivo, por exemplo 0C para a rotação do motor. |
| STFT, LTFT | *Fuel trim* de curto e longo prazo (correção de combustível): quanto o motor corrige a mistura, em porcentagem. |
| Lambda | A proporção entre ar e combustível. 1 é o ideal para um motor a gasolina. |
| SOC | *State of charge* (estado de carga) de uma bateria. |
| SOH | *State of health* (estado de saúde): o que resta da capacidade original da bateria, segundo a estimativa do carro. |

## Carro e rede

| Termo | Significado |
|---|---|
| ECU | *Electronic control unit* (unidade de controle eletrônico, a central): um dos muitos computadores pequenos de um carro. |
| VIN | *Vehicle identification number* (número do chassi), 17 caracteres. |
| OBD-II, EOBD | O padrão de diagnóstico que todo carro mais novo precisa seguir, e sua versão europeia. |
| CAN | A rede que liga as centrais. |
| CAN FD | Um CAN mais rápido, com mensagens mais longas. |
| K-Line | Um fio único e lento para diagnóstico em carros antigos. |
| Gateway | A central que fica entre a tomada de diagnóstico e as outras redes. |
| UDS | *Unified Diagnostic Services* (serviços unificados de diagnóstico): a linguagem das centrais modernas. |
| KWP1281, KWP2000 | Linguagens de diagnóstico antigas, principalmente do grupo VW. |
| J1939 | O padrão de rede de caminhões e ônibus. |
| DoIP | Diagnóstico por cabo de rede. |

## Adaptadores

| Termo | Significado |
|---|---|
| ELM327 | O chip, ou suas muitas cópias, da maioria dos adaptadores baratos. |
| STN | O chip dos adaptadores OBDLink, que entende mais que um ELM327. |
| Cabo KKL | Um cabo USB com ligação direta à K-Line, também chamado VAG 409.1. |
| Cabo ENET | Um cabo de rede para BMW e Mini. |
| J2534, PassThru | Um padrão para os drivers de interfaces profissionais no Windows. |
| Bluetooth LE | *Low Energy* (baixo consumo): o Bluetooth mais novo, sem pareamento, e o único que o iPhone libera para qualquer app. |

## Oficina

| Termo | Significado |
|---|---|
| Ajuste básico | A central aprende os batentes de uma peça, por exemplo da borboleta. |
| Adaptação | Um valor de correção guardado em uma central. Esta versão do Caruspex só o lê. |
| Teste de saídas | A central movimenta suas peças uma depois da outra, para que você possa ouvi-las ou vê-las. |
| Codificação, reprogramação | Mudar a configuração ou o programa de uma central. Esta versão não codifica, e o Caruspex nunca reprograma. |
