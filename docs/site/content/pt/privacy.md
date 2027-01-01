# Privacidade

O Caruspex trabalha no seu computador. Ele não tem conta, nem nuvem, nem rastreamento.

## O que é guardado

Tudo fica no seu computador:

| O quê | Quando | Onde |
|---|---|---|
| Configurações | sempre | a pasta de configurações do seu sistema (o botão **Abrir local de armazenamento** nas configurações mostra qual é) |
| Garagem: VIN, carro, verificações, leituras do hodômetro, as dez últimas buscas de todas as centralinas (números de peça, versões de software, códigos de falha), os vinte últimos resultados dos testes de componentes (modo 06), a última conexão que funcionou, o que distingue carros sem VIN (número de série e software das centralinas), os adaptadores atribuídos a um carro | depois de conectar um carro | ao lado das configurações, na pasta de dados do Caruspex |
| O que o Caruspex escreveu num carro (por enquanto só no de demonstração): hora, VIN, número de peça da central, valor antigo e novo, códigos de avaria antes e depois | só quando manda escrever algo | a pasta `writes` ao lado da garagem |
| Gravações e arquivos CSV | só quando você inicia | onde você salvar |
| Os últimos minutos dos valores ao vivo, no máximo dez | enquanto você mede valores ao vivo | só na memória, até conectar o próximo carro ou fechar o Caruspex |
| Arquivo de calendário com as datas de manutenção: nome do carro, serviços com suas notas, sem o VIN | só quando você o salva | onde você salvar |
| Arquivo de log | só se você ativar nas configurações | o caminho que você escolher |
| Relatórios de travamento | só se o Caruspex travar | a pasta `crash-reports` ao lado da garagem |
| Relatórios de problemas | só se um relatório tiver de esperar pela internet, e os números dos relatórios enviados | a pasta `problem-reports` ao lado da garagem |
| Valores ao vivo próprios | só se você importar uma lista | `custom_pids.csv`, `kept_values.json`, ao lado das configurações |
| Relatórios do primeiro teste KKL | só quando guarda um | a pasta `test-reports` dentro da pasta das definições; o VIN e o número do imobilizador são encurtados, a menos que marque a caixa |
| Dados de calibração de um sensor | só quando você adiciona uma curva na garagem | a pasta `calibration` ao lado de `garage.json`, sem data, posição nem VIN |

Você pode apagar qualquer um desses arquivos a qualquer momento. No telemóvel, a cópia de segurança do sistema (Google, iCloud) pode conter uma cópia.

## O que é enviado

Em cada instalação, também depois de atualizar a partir de uma versão mais antiga, o Caruspex pergunta uma vez se deve procurar atualizações. Só depois de um sim pergunta ao GitHub se existe uma versão mais nova, ao iniciar e a cada seis horas enquanto está em execução. Nada sobre você ou o carro vai junto. Sem um sim, nenhum pedido vai para o GitHub. Você pode mudar isso a qualquer momento nas configurações, em **Janela e idioma**. Fora isso, o Caruspex só se conecta à internet quando você envia um relatório de problema ou o arquivo de uma verificação completa (veja abaixo). A conversa com um adaptador Wi-Fi, um cabo ENET ou um carro DoIP fica na sua rede local.

A partir da versão 0.42 há mais uma solicitação, e só se você escolher um país para o preço do combustível no computador de bordo. Nesse caso, o Caruspex baixa, no máximo uma vez por dia, um pequeno arquivo com os preços médios de todos os países do site dele, hospedado no GitHub. O país escolhido não é enviado. O GitHub vê o seu endereço IP e a versão do Caruspex.

Só as versões publicadas no GitHub procuram atualizações; uma cópia que compile sozinho nunca o faz. Quando o Caruspex procura ou transfere uma atualização, o GitHub vê, como em qualquer transferência, o endereço IP do computador e a versão do Caruspex; o próprio Caruspex não envia nem guarda mais nada, e ninguém mais, nem o projeto, vê isso. Aplica-se a declaração de privacidade do GitHub. As atualizações são transferidas apenas das versões do repositório do Caruspex. Botões como **Relatar no GitHub** apenas abrem o seu navegador; o que publica lá é decisão sua. Instalado pelo F-Droid, o Caruspex não pergunta e nunca procura atualizações: quem as traz é o F-Droid.

## iPhone e iPad

O Caruspex pede o Bluetooth para chegar a um adaptador Bluetooth LE e a rede local para chegar a um adaptador Wi-Fi. Nunca pede a sua localização. A partir da versão 0.42, a versão do TestFlight pergunta uma vez se pode procurar versões novas no GitHub, como descrito acima. De resto, a aplicação só se liga à internet quando envia um relatório de problema ou o ficheiro de uma verificação completa; as novas versões chegam através da Apple. Se instalar uma versão de teste pelo TestFlight, a Apple transmite ao projeto os relatórios de falhas, os números de utilização e os comentários que enviar. Aplica-se a política de privacidade da Apple.

## Android

Até ao Android 11, o sistema só deixa uma aplicação encontrar adaptadores Bluetooth LE com a permissão de localização. O Caruspex pede-a só por isso e nunca lê a sua localização. A partir do Android 12 pede em vez disso a permissão de Bluetooth, marcada como nunca usada para a localização. Se um adaptador Bluetooth clássico recusar a ligação, o Caruspex verifica se a aplicação Torque está instalada, porque ela pode estar a ocupar o adaptador. Serve apenas para mostrar uma indicação no ecrã.

## Relatórios de problemas só a pedido

Se algo não funcionar ou o Caruspex travar, **Comunicar um problema** cria um relatório no seu computador: versão, sistema, idioma, a página aberta, o erro, o tipo de adaptador e se está ligado, quantas centralinas e códigos foram encontrados, o protocolo, a marca, o modelo e o ano do carro, e os últimos pedidos ao carro com as respostas. Também diz que páginas você abriu, que botões pressionou e o que o programa estava a fazer, com tempos, mas nunca o que você digitou. São cortados os últimos sete caracteres do VIN, os números de série, o número do imobilizador, os endereços, o nome do adaptador, as suas notas da garagem e a sua pasta pessoal. **O que é enviado?** mostra o texto exato. Você pode copiá-lo, salvá-lo ou relatá-lo no GitHub, onde é público. No Android, no iPhone e no Mac, também indica se o Caruspex pode usar o Bluetooth. De um aparelho Bluetooth LE, constam também os números técnicos dos seus serviços, sem o nome nem o endereço. Você também pode enviá-lo por e-mail; o projeto vê então o seu endereço de e-mail. No GitHub, o nome da sua conta aparece ao lado.

**Verificar o carro todo** lê tudo uma vez e regista cada pedido ao adaptador e ao carro com a resposta e o tempo, mesmo com o registo desligado. Com isso o Caruspex cria um ficheiro: esse registo e um relatório como o anterior, com os códigos de avaria. São retirados os mesmos dados. A janela mostra o que contém, e não vai para lado nenhum se não carregares em **Enviar o ficheiro** ou o guardares e passares tu. O registo por limpar é apagado assim que o ficheiro está pronto, e o ficheiro quando fechas a janela. No teu dispositivo só fica o que guardaste.

**Enviar de forma anónima** e **Enviar o ficheiro** enviam o relatório ou o arquivo ao servidor do projeto, e só quando você toca neles. O servidor é operado pelo desenvolvedor do Caruspex (SenseiIssei, dev@senseiissei.dev) e fica na IONOS SE, na Alemanha. Relatórios e arquivos ficam lá no máximo 30 dias e depois são apagados. Para corrigir um erro, uma cópia pode ir para o computador do projeto; ela também é apagada no máximo após 180 dias. A transmissão é criptografada. Durante ela o servidor vê o seu endereço IP, mantém-no alguns minutos na memória como proteção contra uma enxurrada de pedidos e não o anota em lugar nenhum. Se o envio não funcionar no momento, um relatório espera no seu dispositivo no máximo 30 dias e sai assim que for possível; até lá você pode apagá-lo nas configurações, em **Os meus relatórios**. Um arquivo não espera. O seu endereço de e-mail só está no relatório se você mesmo o escrever porque quer uma resposta; o relatório então deixa de ser anónimo.

Depois de um conserto, o Caruspex pergunta o que era. A resposta fica no seu dispositivo. Se você tocar em **Compartilhar**, a janela mostra o texto antes que algo saia: o código de falha, o tipo de carro, a peça e a frase que você escreveu. Você pode enviá-lo de forma anónima ao servidor indicado acima, ou abrir o GitHub no navegador ou um e-mail; nada é enviado sozinho.

## Responsável e os seus direitos

O responsável pelos dados que chegam ao projeto é:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

O Caruspex é um projeto de passatempo de uma pessoa singular, não uma empresa.

**Base legal:** Trato os relatórios e arquivos com o seu consentimento (art. 6.º, n.º 1, alínea a do RGPD), que você dá ao tocar no botão. O facto de o servidor manter o endereço IP por pouco tempo na memória baseia-se no interesse legítimo de o proteger contra uma enxurrada de pedidos (art. 6.º, n.º 1, alínea f do RGPD). Você não tem de enviar nada; o Caruspex também funciona sem isso.

**Os seus direitos:** Você pode pedir acesso aos seus dados, fazer com que sejam corrigidos, apagados ou que o seu tratamento seja limitado, recebê-los num formato comum e opor-se ao tratamento. Pode retirar o seu consentimento a qualquer momento para o futuro. Para isso, escreva para o endereço acima e indique o número do seu relatório. Sem o número, um relatório anónimo não pode ser associado a ninguém.

**Reclamação:** Você pode apresentar uma reclamação a uma autoridade de proteção de dados, por exemplo à do lugar onde mora.

## Programas de IA (servidor MCP)

A partir da versão 0.33, a ferramenta de linha de comando `caruspex_cli` pode servir como servidor MCP para programas de IA como o Claude Desktop. Ela só funciona se você mesmo a incluir lá. O Caruspex continua sem enviar nada para a internet, mas entrega suas respostas ao programa de IA, e a maioria desses programas as repassa ao fornecedor da IA.

Essas respostas contêm códigos de falha, valores ao vivo, marca, modelo e ano do carro, números de peça e um VIN encurtado. O VIN completo e os números de série só aparecem se você iniciar o servidor com `--full-ids`. A garagem nunca é lida. O que o fornecedor da IA faz com as respostas está na política de privacidade dele.

O aplicativo pode emprestar a conexão dele a esse servidor, mas só se você ligar **A IA acompanha** nas configurações, e só até você fechar o Caruspex. As mesmas respostas vão então para a IA, sempre com o VIN encurtado, mesmo com `--full-ids`. Um sinal na barra de título mostra que está ligado e o que está sendo lido. As últimas 20 consultas ficam apenas na memória.

## Compartilhar gravações sem dados pessoais

Gravações de carros reais ajudam a deixar o Caruspex melhor para mais carros. **Compartilhar gravação** prepara uma cópia e mostra exatamente o que fica e o que sai:

- **Removido**: os últimos dígitos do VIN (em todo o arquivo), o nome da porta e o endereço Bluetooth ou de rede do adaptador, o horário, os números de série e códigos de oficina, e os números do imobilizador e do adaptador.
- **Nunca numa gravação**: sua localização e seus dados de usuário.
- **Fica**: os pedidos e as respostas, o tipo de adaptador, o protocolo e a data. Se um fabricante guarda um número de série em um lugar próprio, ele ainda pode aparecer em uma resposta.

O arquivo fica no seu computador até você mesmo salvar e anexar a uma issue no GitHub. Nada é enviado automaticamente.

## O programa de testes

O [formulário de relatório de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pergunta o carro, o ano, o motor e o adaptador. Ele só pede um VIN encurtado; nunca publique o VIN completo, sua placa ou seu nome.

## Caruspex Web

O Caruspex Web funciona inteiramente no navegador. A página carrega apenas os seus próprios arquivos do GitHub Pages; como em qualquer site, o GitHub vê o endereço IP. O adaptador só fala com a aba aberta, os códigos de falha não são enviados a lugar nenhum e nada é guardado depois da visita: sem conta, sem cookies, sem contagem. A política de segurança da página bloqueia conexões com qualquer outro endereço. Os códigos de falha só são apagados depois de você confirmar.
