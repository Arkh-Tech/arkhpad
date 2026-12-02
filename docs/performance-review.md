# ArkhPad — revisão final de desempenho (07.5.4.4)

Esta etapa consolida as otimizações 07.5.4.1–07.5.4.3. Não muda o
comportamento de produção, a arquitetura, as dependências nem o lockfile.

## Executar a revisão

Na raiz do projeto, em uma máquina de desenvolvimento:

```sh
bash scripts/validate.sh --no-run
bash scripts/performance-review.sh --diagnostics
bash scripts/performance-review.sh --fixtures
```

O primeiro comando executa a validação normal. O segundo executa em série
os quatro diagnósticos anteriores e a nova matriz (cinco testes ignorados
na execução normal). O terceiro cria arquivos sintéticos em um diretório
temporário separado do projeto, com permissão privada; o diretório não é
apagado automaticamente. Não use arquivos pessoais para os testes destrutivos.

A matriz mede documentos de 1.000, 12.000 e 32.000 linhas lógicas com
Unicode, com e sem quebra visual. Informa bytes, caracteres, estatísticas,
busca exata, análise léxica, construção do LayoutJob, primeiro layout e
índice visual, mais cinco construções/layouts repetidos dentro do mesmo
frame. Verifica contagens, ocorrência por linha, conteúdo do layout e
posição do índice em comparação com a varredura de referência. Não mede
latência da thread gráfica completa, FPS, GPU, tempo de abertura real,
RSS ou latência dos workers. Os tempos de sintaxe e busca são do cálculo
isolado, não da execução assíncrona. Não há limite de tempo obrigatório.

## Revisão gráfica manual (release)

Compile antes de medir, para excluir o custo do compilador:

```sh
cargo build --locked --release
./target/release/arkhpad
```

No Windows, use `target/release/arkhpad.exe`. No macOS, a compilação e a
integração ainda não estão homologadas. Feche instâncias existentes antes
de iniciar uma medição, para que a instância única não encaminhe os arquivos
para outro processo. Registre o hardware, SO, backend gráfico e toolchain.

Abra os arquivos de teste, do menor ao maior. Os `.rs` contêm uma ocorrência
de `ação` por linha; `long-line.txt` contém um marcador `FIM` no final.

| Cenário | Verificar | Resultado local |
| --- | --- | --- |
| Abrir cada arquivo (1.000, 12.000, 32.000, 160.000 linhas) | Tempo percebido até texto aparecer, barra de status e responsividade | Pendente |
| Rolar até o final e voltar | Numeração correta e ausência de saltos indevidos | Pendente |
| Alternar quebra, zoom e quatro temas | Texto, seleção, cores e numeração preservados | Pendente |
| Buscar `ação` e navegar até última ocorrência | Contagem igual ao número de linhas geradas; seleção visível | Pendente |
| Substituir em uma cópia, desfazer e refazer | Conteúdo, estatísticas e marcador de alterações corretos | Pendente |
| Abrir arquivo de linha longa, buscar `FIM` | Rolagem horizontal sem quebra e rolagem visual com quebra | Pendente |
| Abrir várias abas, editar e alternar | Estado independente; ausência de perda de alterações | Pendente |
| Fechar a busca, abas e aplicativo | Proteção de alterações e comportamento de encerramento | Pendente |

Registre travamentos, pausas perceptíveis ou consumo excessivo; não trate a
aprovação dos microdiagnósticos como comprovação de fluidez para todo tamanho.
No Linux, opcionalmente execute `/usr/bin/time -v ./target/release/arkhpad`
e anote o RSS máximo após fechar a aplicação. Compare a mesma sequência
com o mesmo hardware e perfil. RSS inclui o runtime, glifos e outras
alocações; não é equivalente ao payload dos índices. Abra o arquivo maior
por último, interrompa se faltar memória e não salve sobre arquivos reais.

## Limites conhecidos e decisões de encerramento

- `TextEdit` mantém layout integral e o primeiro layout continua síncrono;
  quebra de linha, zoom e alterações podem exigir novo layout. Virtualização
  não foi implementada e deve ser considerada apenas com evidência real.
- O documento mantém texto atual e conteúdo salvo para detectar alterações
  exatamente. O histórico de desfazer do egui também pode usar memória.
- Estatísticas e índices são reconstruídos quando o conteúdo/layout muda;
  consultas estáveis são baratas, mas digitação em arquivos grandes ainda
  tem trabalho proporcional ao tamanho do documento.
- O realce de sintaxe recua para texto simples acima de 512 KiB ou 32.768
  trechos. A busca não trunca ocorrências: resultados densos podem consumir
  memória e ações explícitas podem calcular de forma síncrona.
- Leitura e análise assíncronas não tornam toda a renderização assíncrona.
- A leitura suporta UTF-8; o salvamento de arquivos usa escrita direta,
  sem recuperação automática, salvamento atômico ou monitoramento externo.
  Essas melhorias pertencem às etapas futuras, não à revisão de desempenho.

Se os diagnósticos e a revisão gráfica forem aceitáveis no uso real, encerre
esta fase sem reescrever o editor. Registre resultados locais antes de
publicar números no README; não prometa suporte ilimitado a arquivos grandes.
