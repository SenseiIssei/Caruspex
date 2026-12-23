# Privacidade

O Caruspex trabalha no seu computador. Ele não tem conta, nem nuvem, nem rastreamento.

## O que é guardado

Tudo fica no seu computador:

| O quê | Quando | Onde |
|---|---|---|
| Configurações | sempre | a pasta de configurações do seu sistema (o botão **Abrir local de armazenamento** nas configurações mostra qual é) |
| Garagem: VIN, carro, verificações, leituras do hodômetro, as dez últimas buscas de todas as centralinas (números de peça, versões de software, códigos de falha), os vinte últimos resultados dos testes de componentes (modo 06), a última conexão que funcionou | depois de conectar um carro | ao lado das configurações, na pasta de dados do Caruspex |
| Gravações e arquivos CSV | só quando você inicia | onde você salvar |
| Arquivo de log | só se você ativar nas configurações | o caminho que você escolher |
| Relatórios de travamento | só se o Caruspex travar | a pasta `crash-reports` ao lado da garagem |
| Relatórios do primeiro teste KKL | só quando guarda um | a pasta `test-reports` dentro da pasta das definições; o VIN e o número do imobilizador são encurtados, a menos que marque a caixa |

Você pode apagar qualquer um desses arquivos a qualquer momento.

## O que é enviado

Em cada instalação, também depois de atualizar a partir de uma versão mais antiga, o Caruspex pergunta uma vez se deve procurar atualizações. Só depois de um sim pergunta ao GitHub se existe uma versão mais nova, ao iniciar e a cada seis horas enquanto está em execução. Nada sobre você ou o carro vai junto. Sem um sim, nenhum pedido vai para o GitHub. Você pode mudar isso a qualquer momento nas configurações, em **Janela e idioma**. Fora isso, o Caruspex não se conecta à internet. A conversa com um adaptador Wi-Fi, um cabo ENET ou um carro DoIP fica na sua rede local.

Só as versões publicadas no GitHub procuram atualizações; uma cópia que compile sozinho nunca o faz. Quando o Caruspex procura ou transfere uma atualização, o GitHub vê, como em qualquer transferência, o endereço IP do computador e a versão do Caruspex; o próprio Caruspex não envia nem guarda mais nada, e ninguém mais, nem o projeto, vê isso. Aplica-se a declaração de privacidade do GitHub. As atualizações são transferidas apenas das versões do repositório do Caruspex. Botões como **Relatar no GitHub** apenas abrem o seu navegador; o que publica lá é decisão sua.

## iPhone e iPad

O Caruspex pede o Bluetooth para chegar a um adaptador Bluetooth LE e a rede local para chegar a um adaptador Wi-Fi. Nunca pede a sua localização. A aplicação não procura atualizações nem se liga à internet; as novas versões chegam através da Apple. Se instalar uma versão de teste pelo TestFlight, a Apple transmite ao projeto os relatórios de falhas, os números de utilização e os comentários que enviar. Aplica-se a política de privacidade da Apple.

## Android

Até ao Android 11, o sistema só deixa uma aplicação encontrar adaptadores Bluetooth LE com a permissão de localização. O Caruspex pede-a só por isso e nunca lê a sua localização. A partir do Android 12 pede em vez disso a permissão de Bluetooth, marcada como nunca usada para a localização.

## Relatórios de travamento só a pedido

Se o Caruspex travar, ele escreve um relatório curto no seu computador: versão, sistema, o ponto no código e a cadeia de chamadas. VINs, os bytes da comunicação com o carro e a sua pasta pessoal são cortados. Nada é enviado. O Caruspex mostra o relatório e oferece dois botões: **Relatar no GitHub** abre no navegador uma issue já preenchida, que você lê e altera antes de publicar, **Não relatar** deixa o relatório de lado.

## Compartilhar gravações sem dados pessoais

Gravações de carros reais ajudam a deixar o Caruspex melhor para mais carros. **Compartilhar gravação** prepara uma cópia e mostra exatamente o que fica e o que sai:

- **Removido**: os últimos dígitos do VIN (em todo o arquivo), o nome da porta e o endereço Bluetooth ou de rede do adaptador, o horário.
- **Nunca numa gravação**: sua localização e seus dados de usuário.
- **Fica**: os pedidos e as respostas, o tipo de adaptador, o protocolo e a data.

O arquivo fica no seu computador até você mesmo salvar e anexar a uma issue no GitHub. Nada é enviado automaticamente.

## O programa de testes

O [formulário de relatório de teste](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pergunta o carro, o ano, o motor e o adaptador. Ele só pede um VIN encurtado; nunca publique o VIN completo, sua placa ou seu nome.

## Caruspex Web

O Caruspex Web funciona inteiramente no navegador. A página carrega apenas os seus próprios arquivos do GitHub Pages; como em qualquer site, o GitHub vê o endereço IP. O adaptador só fala com a aba aberta, os códigos de falha não são enviados a lugar nenhum e nada é guardado depois da visita: sem conta, sem cookies, sem contagem. A política de segurança da página bloqueia conexões com qualquer outro endereço. Os códigos de falha só são apagados depois de você confirmar.
