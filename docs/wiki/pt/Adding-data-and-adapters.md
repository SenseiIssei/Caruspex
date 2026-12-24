<!-- en: dc3e4280 -->
# Adicionando dados e adaptadores

A versão curta das mudanças mais comuns. A versão longa está em
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Ainda não tem código? Um
[relatório](Reporting-a-problem.md) com uma fonte também ajuda.

## Um veículo

1. Acrescente uma linha ao arquivo correspondente em `data/vehicles/`, uma por geração de modelo, com a fonte na última coluna.
   Uma marca nova vai primeiro em `brands.csv`.
2. Se você sabe o local exato da tomada, acrescente-o em `data/obd_sockets.csv`.
3. Rode os geradores e os testes:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Um código de falha

1. Códigos genéricos ficam em `tools/dtc/generic.py` e `extended.csv`, códigos de fabricante em `brand_codes.csv` e `brands.py`.
2. Informe a fonte. Um código conta como *confirmado* com duas fontes independentes, caso contrário como *único*, e o app avisa.
3. Rode `python tools/gen_dtc.py`. Textos novos precisam de todos os idiomas, veja [Traduções](Translations.md).

## Uma central

Acrescente uma linha ao arquivo da marca em `data/ecus/` com o endereço, os nomes em alemão e inglês e a fonte. Rode
`python tools/gen_ecus.py`. Se consultar a central puder disparar o alarme do carro, marque isso na coluna `alarm`.

## Valores do fabricante

Um CSV em `data/pids/` no formato do app Torque, com algumas colunas a mais. Cada valor informa sua fonte. Rode
`python tools/gen_pids.py` e depois teste o pacote em uma gravação:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Os valores em `data/obdb/` e `data/opendbc/` vêm de outros projetos. Corrija-os lá.

## Um adaptador

1. Um caminho novo até um ELM327 implementa `Transport` em `caruspex-link`. Um cabo K-Line implementa `ByteStream`. Uma interface
   de rede ou CAN vai em `caruspex-net` e termina em algo que responde como um ELM327.
2. Teste com uma imitação do aparelho.
3. Acrescente um trabalho no worker, um comando e a opção na página Conectar.
4. Documente no site e nesta wiki, e inclua-o no formulário de relatório de teste.

## Um carro testado

Uma entrada em `data/tested.json` com o número do relatório público. Depois rode `python tools/readme_languages.py`.
