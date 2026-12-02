# ArkhPad — Etapa 07.4

Revisão visual da Etapa 03. Sem dependências novas.

- Arkh Dark: fundo #101010, superfícies #181818, texto #E5E5E5, destaque #22C55E.
- Arkh Light: fundo #FFFFFF, superfícies #F5F5F5, texto #171717, destaque #15803D.
- Charm Light: fundo #FFF9FA, superfícies #F3E8EF, texto #302830, destaque #82445F.
- Charm Dark: fundo #19151B, superfícies #251E28, texto #EDE4EC, destaque #D99AB9.
- Temas oficiais: Arkh e Charm, disponíveis no menu Exibir.
- Ícone verde aprovado em SVG, PNG, ICO e RGBA (128 × 128).

Copie src/ e assets/ para a raiz do projeto, preservando Cargo.toml e Cargo.lock.
Execute cargo fmt, cargo check, cargo test e cargo run.
Teste os quatro temas, a seleção, o ícone e o fluxo de arquivos.
Tema inicial Arkh Dark quando não há preferências salvas. A Etapa 06 guarda tema, zoom, quebra de linha e numeração em `arkhpad/preferences.conf` dentro do diretório de configuração do usuário (`$XDG_CONFIG_HOME` ou `~/.config` no Linux; `%APPDATA%` no Windows). As abas continuam independentes; documentos e sessões não são restaurados.
O ícone da janela depende do compositor; integração do ícone do executável Windows fica para distribuição.
## Realce de sintaxe (Etapa 07.5.2)

O realce é automático pela extensão ou por nomes conhecidos: Rust, PHP,
JavaScript, TypeScript, HTML, CSS, JSON, Python, C, C++, C#, Java, Go, Lua,
SQL, Shell, PowerShell, Batch, Markdown, TOML, YAML, INI, .env, XML, SCSS,
Dockerfile, Makefile, Git Ignore e logs. Arquivos desconhecidos ou sem nome
continuam como texto simples. Os novos perfis são léxicos e simplificados;
por exemplo, blocos de código Markdown recebem realce uniforme, sem analisar
uma segunda linguagem, e a detecção não usa shebang. As cores acompanham o tema atual e não alteram o arquivo.
O cache por aba evita repetir a análise quando o conteúdo permanece igual.
Acima de 512 KiB ou de 32.768 trechos de cor, o editor usa texto simples,
sem desativar a busca. O realce é léxico: não valida a sintaxe nem resolve
símbolos. Na barra de status, escolha Automático (extensão/nome), Texto
simples ou uma linguagem específica. A escolha é individual por aba e não
altera o arquivo; novas abas começam em Automático. Salvar como redetecta
a linguagem no modo automático; o modo manual permanece até ser alterado.
Em **Exibir > Realce de sintaxe** ou nas configurações, ligue/desligue as
cores da aba atual. A preferência `syntax_enabled` é salva, ligada por padrão
em configurações antigas. Novas abas herdam a opção da aba ativa, mas não
a escolha manual de linguagem. Desligar as cores preserva essa escolha e
não interfere nos destaques da busca.

### Desempenho (Etapa 07.5.3)

A busca reutiliza as ocorrências por aba enquanto conteúdo, termo e modo de
maiúsculas/minúsculas não mudam. O cache retém até 1 MiB de texto e termo
combinados e 65.536 ocorrências; acima disso a busca continua completa sem
reter o cache. Fechar a busca libera seu cache. A busca Unicode mapeia os
limites em ordem, sem uma tabela de offsets por caractere; para texto e
termo ASCII, os offsets são diretos. Substituir todas monta o resultado
em uma passagem pelas ocorrências, sem deslocamentos repetidos no texto.
O limite anterior de realce sintático (512 KiB / 32.768 trechos) permanece.
O TextEdit ainda renderiza o documento inteiro; esta etapa não introduz
edição virtualizada de arquivos muito grandes.

#### Busca responsiva (Etapa 07.5.3.1)

A partir de 16 KiB, a busca automática aguarda 180 ms sem mudanças e usa
uma thread auxiliar por aba (no máximo uma tarefa em execução por aba).
Resultados antigos são descartados. A busca em documentos grandes mantém
um snapshot e o resultado completo enquanto a barra está aberta; fechar a
barra libera esse cache. A partir da Etapa 07.5.3.4, se houver mais de 2.048
ocorrências ou o documento ultrapassar 512 KiB, o destaque é desenhado
sobre as ocorrências visíveis, sem inserir todas as cores no layout.
A navegação e a substituição continuam completas; ações explícitas antes
do fim da busca podem calcular o resultado síncronamente. A edição e a
renderização do TextEdit permanecem na thread gráfica.

#### Carregamento assíncrono (Etapa 07.5.3.2)

Abertura pelo menu, argumentos, instância única e arrastar/soltar usa uma
fila FIFO com uma leitura por vez em thread auxiliar. A leitura UTF-8 e a
criação da cópia salva do documento ocorrem fora da interface. A barra de
status indica a abertura; as abas existentes continuam editáveis durante
essa leitura. Resultados são aplicados na thread gráfica, um arquivo por
vez, sem substituir buffers existentes. A aba inicial só é reaproveitada
se ainda for a original, vazia e sem alterações. Modais e ações de edição
pendentes adiam a aplicação do resultado. Solicitações IPC permanecem no
disco até o processamento do lote; outros pedidos IPC aguardam o lote.
Ao fechar o aplicativo, não é necessário aguardar a leitura em andamento.
A abertura do seletor nativo, a checagem de caminhos duplicados e o primeiro
layout do TextEdit continuam síncronos; arquivos grandes ainda podem
apresentar uma pausa na primeira renderização.

#### Realce sintático assíncrono (Etapa 07.5.3.3)

A análise léxica de todos os formatos reconhecidos roda fora da thread
da interface, com no máximo uma tarefa em andamento por aba. A primeira
análise e a troca de linguagem são imediatas; edições em documentos a
partir de 16 KiB aguardam 100 ms sem mudanças. Enquanto não existe um
resultado para o conteúdo e a linguagem atuais, o texto fica temporariamente
sem cores sintáticas, preservando a busca e a seleção. Resultados antigos
são descartados; trocar tema ou zoom não exige nova análise. Os limites de
512 KiB e 32.768 trechos continuam iguais. O layout e a pintura do TextEdit
continuam na thread gráfica; não há virtualização nesta etapa.

#### Realce de busca por área visível (Etapa 07.5.3.4)

Pesquisas densas ou documentos acima de 512 KiB reutilizam a geometria do
TextEdit e desenham o realce translúcido na área visível, com sublinhado na
ocorrência ativa. Os limites anteriores passam a escolher a estratégia de
pintura, não a quantidade de resultados realçados na tela. A busca completa
continua assíncrona e a contagem, navegação e substituição não são limitadas.
O índice de linhas renderizadas e pontos de referência UTF-8 é reutilizado
enquanto o layout não mudar; fechar ou limpar a busca libera esse índice.
A rolagem não exige inserir novos trechos de pesquisa no layout. O editor
continua utilizando TextEdit integral, sem virtualizar o documento inteiro.

#### Navegação e rolagem (Etapa 07.5.3.4.1)

As setas da busca e Enter revelam automaticamente a ocorrência selecionada,
com rolagem vertical e horizontal quando necessário. PgUp/PgDown movem o
cursor por aproximadamente uma página visual quando o editor tem foco;
Shift+PgUp/PgDown estendem a seleção. A distância acompanha a altura da área
visível, o zoom e a quebra de linha. A rolagem manual não é forçada de volta
à ocorrência ativa: a revelação ocorre somente em um comando de navegação.

#### Diagnóstico e otimização de memória e renderização (Etapa 07.5.4.1)

A numeração de linhas localiza a primeira linha visual por busca binária,
sem percorrer todas as linhas acima da área visível a cada rolagem quando
o layout está em cache. O índice esparso armazena a posição de caracteres,
a linha lógica e o início de linha a cada 128 linhas visuais. A busca por
área visível usa a mesma estrutura esparsa em vez de um offset por linha.
Cada cache mantém apenas uma referência fraca ao layout original; alterações
no layout invalidam o índice. Desativar a numeração libera seu cache.
A primeira construção do índice ainda percorre todas as linhas visuais.
A pintura e os realces continuam completos, incluindo UTF-8, linhas vazias
e linhas quebradas visualmente. O TextEdit continua integral; esta etapa não
introduz virtualização, nem modifica a edição ou o histórico de desfazer.

Diagnóstico reproduzível (opcional, fora da validação habitual):

```sh
cargo test --locked --release row_index_diagnostics -- --ignored --nocapture
```

O diagnóstico usa 20.000 linhas lógicas com Unicode e informa o tempo do
primeiro layout, da construção do índice e de 200 consultas próximas ao fim
por varredura sequencial e por índice esparso. Também compara os bytes do
vetor denso anterior com o novo vetor de pontos de referência. São medidas
locais, sem limiares de tempo obrigatórios. Os bytes não representam o RSS
do processo nem incluem texto, glifos, checkpoints UTF-8 ou undo. Para uma
medição complementar no Linux, use `/usr/bin/time -v` sobre o executável de
teste release já compilado, com os mesmos argumentos de filtro e `--ignored
--nocapture`. A compilação não deve fazer parte da medição de memória.
Compare sempre na mesma máquina, com a mesma toolchain e perfil de build.

#### Estatísticas dos documentos (Etapa 07.5.4.2)

Cada documento mantém um cache independente de caracteres, linhas lógicas e
posição do cursor. A primeira consulta após uma alteração percorre o texto
uma vez e registra o offset UTF-8, a linha e a coluna a cada 1.024 caracteres.
As contagens seguintes são constantes e a posição do cursor percorre no
máximo 1.023 caracteres; a mesma posição é reutilizada diretamente. O índice
não depende do layout, zoom, quebra visual de linha ou tema. A barra de status
e a numeração de linhas compartilham essas estatísticas. Alterações pelo
TextEdit (inclusive desfazer e refazer) e pela substituição invalidam o cache;
consultas e salvamento não invalidam. A contagem mantém a semântica anterior:
caracteres Unicode escalares, LF como quebra lógica, linha final vazia e
colunas iniciadas em 1 (não são colunas visuais nem contagem de grafemas).
A reconstrução após edição ainda é integral; não há virtualização, alteração
no histórico de desfazer nem mudança na verificação de alterações não salvas.

Diagnóstico opcional (compare no mesmo hardware e perfil release):

```sh
cargo test --locked --release document_statistics_diagnostics -- --ignored --nocapture
```

Informa o tempo de construção do índice, de 200 consultas de contagens e
posição próximas ao final do documento, e o tamanho dos pontos de referência.
Compara com as varreduras sequenciais anteriores e verifica a igualdade dos
resultados, sem limiares obrigatórios de tempo. A memória indicada é apenas
a dos pontos de referência utilizados, não o consumo total do aplicativo.

#### Layout e alocações (Etapa 07.5.4.3)

O editor reserva antecipadamente os bytes de texto de layouts fragmentados.
Realce sintático sem busca e busca sem realce sintático usam percursos
especializados. A combinação de ambos mantém a prioridade das ocorrências.
O egui continua responsável por unir seções equivalentes, modelar glifos e
reutilizar seus próprios layouts. Não há um segundo cache de galleys, nem
virtualização ou alteração das regras de seleção e quebra de linha.

O estado de alterações não salvas é consultado em cache por documento.
Uma edição invalida o resultado e a próxima consulta compara o conteúdo
real com o último salvamento, inclusive após desfazer ou refazer. Salvar
atualiza a referência e limpa a marcação. Não se usa hash ou apenas tamanho
para decidir se o documento foi alterado.

Diagnósticos opcionais, sem limite obrigatório de tempo:

```sh
cargo test --locked --release layout_allocation_diagnostics -- --ignored --nocapture
cargo test --locked --release dirty_cache_diagnostics -- --ignored --nocapture
```

O primeiro compara 200 construções de LayoutJob nos modos sintaxe, busca e
combinado, incluindo a capacidade do String e a igualdade das seções. Não
mede rasterização, FPS ou o consumo total de memória. O segundo compara 200
consultas do estado salvo em um documento inalterado.

## Sobre o ArkhPad

Em **Ajuda > Sobre o ArkhPad**, consulte a versão do aplicativo, o ícone
oficial e a assinatura **Powered by Arkh-Tech**. O link institucional abre
no navegador padrão. Feche pelo botão Fechar ou Esc. Enquanto o modal está
aberto, a edição e a abertura externa de arquivos aguardam seu fechamento.

## Integração com o sistema operacional

No Linux, execute `bash scripts/register-desktop.sh` para compilar e instalar o
executável em `~/.local/bin/arkhpad`, registrar os ícones e atualizar a entrada
.desktop com os tipos de arquivo suportados. Não requer sudo e não altera o
editor padrão explicitamente. No Dolphin, utilize **Abrir com > ArkhPad**.
Para também definir as associações padrão de texto e código, execute
`bash scripts/register-desktop.sh --set-defaults` na sessão gráfica do usuário.
A lista inclui `application/json`; não altera explicitamente os padrões de
HTML, XHTML, XML, SVG, navegador ou vídeo. A extensão `.ts` é ambígua no
Linux; não registramos `video/mp2t`. Para editar TypeScript, use **Abrir com**,
arraste para o ArkhPad ou abra pelo menu Arquivo. O sistema pode escolher
associações implícitas quando não existe um padrão; confira com
`xdg-mime query default application/json` e `xdg-mime query default text/html`.

Para abrir um ou mais arquivos locais pelo terminal:

```sh
~/.local/bin/arkhpad "meu arquivo.txt" notas.md
# Durante o desenvolvimento:
cargo run --locked -- "meu arquivo.txt" notas.md
```

Cada arquivo é aberto em uma aba, sem duplicar caminhos já abertos na mesma
janela. A aba vazia inicial é reaproveitada após a primeira abertura bem-sucedida.
Arquivos inexistentes, diretórios e conteúdo que não seja UTF-8 geram erro sem
impedir a abertura dos demais arquivos válidos. O executável também aceita
argumentos de arquivo no Windows, mas o registro de associações do Windows
fica para a distribuição.

### Arrastar e soltar arquivos

Arraste um ou mais arquivos locais do gerenciador de arquivos para a janela
principal. Durante o arraste, um aviso visual usa a cor do tema ativo. Ao
soltar, cada arquivo válido é aberto em uma aba; arquivos já abertos são
selecionados, sem recarregar ou descartar alterações. Diretórios e arquivos
inválidos seguem o tratamento de erros da abertura externa. Se as configurações
estiverem abertas, os arquivos ficam em memória até o modal ser fechado.

### Compatibilidade gráfica Linux

O winit 0.30.13 não recebe arquivos arrastados no Wayland nativo. Em
**Arquivo > Configurações > Compatibilidade gráfica**, escolha Automático
(padrão), Wayland ou X11 / XWayland. Salve, feche completamente o ArkhPad e
abra novamente. Automático e X11 priorizam X11 quando o ambiente anuncia
`DISPLAY`; sem `DISPLAY`, preservam o ambiente original. Wayland preserva
as variáveis originais e a seleção nativa do winit (X11 se Wayland não
estiver disponível). A presença de `DISPLAY` não garante conexão válida.
Se a inicialização X11 falhar, ajuste `display_backend=wayland` no arquivo
`preferences.conf` com o ArkhPad fechado. A escolha não altera a sessão
KDE nem outros aplicativos. Windows e macOS não mudam de comportamento.

Em X11/XWayland, quando o tema selecionado possui `left_ptr`, mas não
possui `default`, o ArkhPad cria um alias no cache do usuário e acrescenta
esse diretório ao `XCURSOR_PATH` apenas no próprio processo. O tema vem de
`XCURSOR_THEME` ou do recurso `Xcursor.theme` consultado via `xrdb`, se
instalado. O tamanho do cursor e os demais arquivos do tema são preservados.
Sem tema identificado ou cache disponível, a inicialização continua normalmente.
Não modifica os temas instalados, nem precisa de sudo.

### Instância única

Novas execuções encaminham os caminhos absolutos à instância existente do
mesmo usuário e encerram sem criar outra janela. Se o arquivo já estiver
aberto, sua aba é selecionada sem recarregar o conteúdo. Uma execução sem
argumentos solicita a ativação da janela existente. No Wayland, o compositor
pode impedir que o aplicativo traga sua janela para frente.

A comunicação é feita por uma fila local em `arkhpad/instance-v1` (no mesmo
diretório de configuração das preferências), protegida por um bloqueio do
sistema operacional. Não usa portas de rede nem bibliotecas adicionais. O
arquivo `instance.lock` pode permanecer após o encerramento: seu bloqueio
é liberado pelo sistema quando o processo termina. Solicitações completas
não confirmadas permanecem na fila para a próxima instância. Não apague o
arquivo de bloqueio enquanto o aplicativo estiver aberto.

Feche todas as versões anteriores do ArkhPad e execute novamente
`bash scripts/register-desktop.sh` para atualizar o binário que o Dolphin usa.

Para tornar o ArkhPad o editor padrão de arquivos de texto no Linux, opcionalmente:

```sh
xdg-mime default br.com.arkhtech.arkhpad.desktop text/plain
xdg-mime query default text/plain
```

O registro de associações pode variar conforme o ambiente gráfico. A compilação
e a integração gráfica devem ser validadas no ambiente local.
