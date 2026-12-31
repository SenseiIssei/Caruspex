<!-- en: bbd42c89 -->
# Dados e geradores

O conhecimento do Caruspex vive em arquivos de texto. Scripts Python os transformam em tabelas Rust, que são embutidas no programa.
**Nunca edite um arquivo em uma pasta `generated`**: mude a fonte dele e rode o gerador. A CI compara os dois.

| Dados | Fonte | Gerador |
|---|---|---|
| Códigos de falha, causas, verificações | `tools/dtc/` | `tools/gen_dtc.py` |
| Veículos, locais da tomada | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Endereços das centrais | `data/ecus/` | `tools/gen_ecus.py` |
| Pacotes de valores do fabricante | `data/pids/` | `tools/gen_pids.py` |
| Valores do OBDb e do opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Códigos de motor | `data/engines/` | `tools/gen_engines.py` |
| Códigos de fabricante do VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Dimensões | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Nomes chineses, japoneses e coreanos dos carros | `data/names/` | `tools/gen_names.py` |
| Formatos de carroceria para a vista 3D | `data/shapes/` | `tools/gen_shapes.py` |
| Recalls | as autoridades | `tools/gen_recalls.py` |
| Carros testados | `data/tested.json` | `tools/readme_languages.py` |

As colunas de cada arquivo são explicadas no início do gerador dele.

## Regras para os dados

- **Cada linha precisa de uma fonte**, e a fonte tem que ser livre: domínio público, CC0, CC BY, CC BY-SA ou uma licença permissiva.
- Nada de software de fabricante, bancos de dados pagos, normas pagas, fóruns, documentos vazados ou projetos GPL.
- Pegue o fato, não a redação. Os textos são do próprio Caruspex.
- Dados sob CC BY-SA ficam em uma pasta própria com a licença deles.
- Uma fórmula errada é pior que nenhuma. Se a fonte não for segura, deixe o valor de fora.

Todas as fontes que foram examinadas, inclusive as inutilizáveis, estão em [docs/code-sources.md](../code-sources.md).

## Rede

Os geradores funcionam offline. Só os com `--fetch` baixam da fonte, para a pasta `.cache`. Uma vez por mês, um workflow procura
novidades nas fontes e abre uma issue.
