<!-- en: e05103cc -->
# Valores ao vivo

## A página

**Valores ao vivo** (modo Profissional) mostra o que os sensores estão medindo agora. O Caruspex pergunta ao carro quais valores
ele tem, então você só vê o que o seu carro oferece.

<img src="../screenshot-live.png" alt="Valores ao vivo com um gráfico" width="800">

- Marque valores para desenhá-los em um único gráfico; busque ou filtre os demais.
- Cada valor tem seu mínimo, média e máximo.
- **Seus próprios limites de alerta**: quando um valor passa de um deles, aparece uma mensagem em todas as páginas, com um som se quiser.
- **Salvar os últimos minutos** guarda depois até dez minutos, mesmo que nenhuma gravação estivesse rodando.
- **Salvar gravação** salva os valores, **Salvar lista de valores** salva quais valores o carro oferece.
- Menos valores de uma vez significa valores mais rápidos. Carros na K-Line são lentos por natureza.

## Todos os valores

**Todos os valores** mostra tudo o que o seu carro entrega, com nome, número e unidade, em tela cheia. O botão está na página inicial,
no modo iniciante também. Você não precisa escolher nada antes.

- Só são pedidos os valores que estão na tela. Quando você rola a lista, o pedido acompanha você.
- Um valor que o carro não entrega três vezes seguidas desaparece. A última linha diz quantos estão escondidos, e **Perguntar novamente**
  os traz de volta.

Alguns carros mais antigos dizem que não têm valores e mesmo assim enviam alguns. Nesse caso o próprio Caruspex pede os valores comuns. Esse caminho ainda
não foi testado em um carro de verdade.

## Valores do fabricante

Além dos valores padrão há pacotes para marcas e modelos específicos, por exemplo temperatura do óleo, pressão dos pneus ou
células da bateria. A maioria vem do projeto livre OBDb e é oferecida automaticamente quando o seu carro é reconhecido.

Alguns motores só fornecem certos valores na *sessão de diagnóstico estendida*. No modo Profissional, o Caruspex a abre apenas
para lê-los, marca esses valores com **Sessão 03** e volta depois. Isso pode ser desativado nas configurações.

Você também pode carregar uma lista no formato CSV do app Torque. O Caruspex só envia dela as linhas que **leem**, e apenas para
os endereços de diagnóstico usuais. As outras linhas ele deixa de fora e diz o porquê.

Uma lista assim pode trazer fórmulas com condições, textos, somas e médias, veja [Equations](../equations.md) (em inglês).
Uma tabela de pontos corrige um sensor que mede de forma irregular, por exemplo o do tanque de combustível. Em um valor que soma
ou suaviza ao longo do tempo, você escolhe se ele continua dali na próxima medição deste carro.

O botão ao lado de um valor desses o ajusta para este carro: desativá-lo de vez, lê-lo em cada medição ou usá-lo como
valor padrão. Se o seu carro não informa o nível de combustível pelo caminho habitual, o seu próprio valor preenche
então o mosaico, os painéis e o computador de bordo. Um valor calculado a partir de outros lê esses outros sozinho.

Uma fórmula também pode usar o que a garagem sabe sobre o carro, por exemplo `car{TankCapacity}` para o tamanho do tanque. Todos os nomes
estão em [Equações](../equations.md).

## Quando um sensor marca errado

O marcador de combustível de alguns carros mostra meio tanque quando não é o caso. Se você sabe qual leitura corresponde a qual quantidade, uma tabela de
pontos corrige isso. O Caruspex pode coletar esses pontos enquanto você dirige e abastece. Isso fica desligado até você ligar para o
carro, em [Calibração](Garage-and-backup.md#calibration) na garagem.

## Painéis

Seus próprios instrumentos, até seis painéis por carro. Cada valor pode ser um número, um mostrador redondo, uma barra ou uma
linha do seu histórico. Só o que está na tela é pedido ao carro.

## Modo direção

Valores grandes para olhar de relance. Ele pode vigiar novas falhas a cada 30 segundos e ler os avisos em voz alta com a voz do
aparelho. A tela para para-brisa espelha a imagem, para um celular deitado sobre o painel à noite.

> Configure com o carro estacionado. Um passageiro pode mexer, o motorista nunca.

## Mais páginas de medição

| Página | O que faz |
|---|---|
| Computador de bordo | distância, consumo, custo e estilo de condução; a viagem fica guardada na garagem. O combustível e o tamanho do motor são guardados para cada carro |
| Potência | tempos de 0 a 100 km/h, 80 a 120 km/h, 0 a 60 mph, o quarto de milha e frenagem, apenas em vias fechadas |
| Comparar viagens | mostra um percurso salvo com seus valores mínimos e máximos, ou sobrepõe dois, por exemplo antes e depois de um conserto. Em um percurso só, você pode dar nome a um momento com **Marcar ponto**, voltar a ele e salvar os valores em volta como arquivo |
| Estatísticas | mínimo, média e máximo da medição em andamento |

O consumo que o próprio carro não informa é calculado a partir da massa de ar e é apenas uma estimativa.
