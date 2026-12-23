# Primeiros passos

## 1. Experimente o carro de demonstração

Você não precisa de um carro para dar uma olhada. Na página **Conectar**, escolha **Carro de demonstração**: ele anda, esquenta, tem algumas falhas guardadas e responde como um ELM327 de verdade. Todas as páginas funcionam com ele.

## 2. Escolha o idioma e o modo

O Caruspex segue o idioma do seu sistema. Em **Configurações** você pode escolher um de 18 idiomas e o visual claro ou escuro; as duas coisas mudam na próxima vez que o programa iniciar.

O **modo iniciante** mostra as páginas do dia a dia. O **modo profissional** acrescenta as ferramentas de oficina: as páginas KKL, adaptação, comandos diretos ao adaptador e endereços das centrais.

## 3. Conecte seu carro

1. Encontre a tomada de diagnóstico: o [assistente de conexão](connect.md) mostra onde ela fica no seu carro.
2. Conecte o adaptador e ligue a ignição. O motor pode estar funcionando, mas não precisa.
3. Na página **Conectar**, escolha o tipo de conexão, ou deixe o Caruspex procurar sozinho em todas as portas.

Na primeira vez que você inicia o programa, o assistente de conexão abre sozinho. Dá para pular qualquer passo, e o assistente pode ser aberto de novo pelas configurações e pela página Conectar.

![A página Conectar](screenshot-connect.png)

## 4. Uma primeira olhada no carro

Depois de conectar, o Caruspex lê o VIN e diz qual carro é. Bons lugares para começar:

- **Verificação de saúde**: um botão, meio minuto, uma nota de 0 a 100 com cada ponto perdido explicado.
- **O que devo fazer agora?**: tudo o que foi encontrado, separado em três níveis.
- A [memória de falhas](faults.md) e os [valores ao vivo](live.md).

![Verificação de saúde](screenshot-health.png)

## 5. Garagem e relatórios

Cada carro é reconhecido pelo VIN e ganha uma entrada própria na garagem, com o histórico das verificações e das leituras do hodômetro. O laudo de inspeção pode ser salvo como PDF para a oficina.

A garagem também guarda as buscas de todas as centralinas e mostra o que mudou entre duas delas: códigos de falha novos e desaparecidos, outro software, outra centralina. Útil antes e depois de uma visita à oficina.

A garagem guarda também os resultados dos testes de componentes (modo 06), os autotestes do catalisador, das sondas lambda e outros. A partir do terceiro resultado dá para ver se um valor está indo para o limite, bem antes de a luz de advertência acender.
