<div align="center">
  <img src="assets/icon.png" alt="Logotipo do ArkhPad" width="104" />
  <h1>ArkhPad</h1>
  <p><strong>Um editor de texto desktop leve, desenvolvido em Rust.</strong></p>
  <p>Feito para a edição do dia a dia. Desenvolvido pela <a href="https://arkhtech.com.br/">Arkh-Tech</a>.</p>
  <p>
    <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-181818?logo=rust&amp;logoColor=white" />
    <img alt="egui 0.37.0" src="https://img.shields.io/badge/egui-0.37.0-15803D" />
    <img alt="Em desenvolvimento" src="https://img.shields.io/badge/status-em%20desenvolvimento-64748b" />
    <a href="LICENSE"><img alt="Licença: Apache 2.0" src="https://img.shields.io/badge/licen%C3%A7a-Apache%202.0-15803D" /></a>
  </p>
  <p><a href="README.md">English</a> · <strong>Português (Brasil)</strong></p>
</div>

<div align="center">
  <img src="docs/screenshots/arkh-dark.png" alt="ArkhPad — Arkh Dark, Realce de sintaxe Rust e múltiplas abas" width="912" />
  <p><sub>Arkh Dark · Captura real do aplicativo</sub></p>
</div>

## Sobre

O ArkhPad é um editor desktop nativo para anotações, configurações, logs e código-fonte. Seu objetivo é simplificar a edição cotidiana com abas independentes, interface compacta e ferramentas úteis, sem a complexidade de uma IDE.

A interface atual está em português brasileiro. O ArkhPad está em desenvolvimento ativo; a primeira release oficial para download está planejada para Linux, Windows e macOS em conjunto.

## Recursos

| Edição | Interface e fluxo de trabalho |
| --- | --- |
| Edição UTF-8, desfazer e refazer | Abas de documentos independentes |
| Localizar, substituir e ir para linha | Quatro temas: Arkh Dark/Light e Charm Dark/Light |
| Busca com ou sem distinção de maiúsculas | Zoom, quebra de linha e numeração |
| Realce léxico de sintaxe automático ou manual | Preferências persistentes e estatísticas |
| Proteção de alterações não salvas | Argumentos de arquivo, arrastar e soltar quando suportado e instância única |

O realce cobre Rust, PHP, JavaScript, TypeScript, HTML, CSS, JSON, Python, C/C++, C#, Java, Go, Lua, SQL, shell, Markdown e outros formatos de texto e configuração. Não é um analisador sintático nem um servidor de linguagem.

## Temas

O ArkhPad inclui quatro temas nativos. Arkh Dark é o padrão; alterne os temas pelo menu Exibir ou pela barra de status. As imagens são capturas reais da interface atual em português brasileiro.

| Arkh Light | Charm Light | Charm Dark |
| :---: | :---: | :---: |
| [![Arkh Light](docs/screenshots/arkh-light.png)](docs/screenshots/arkh-light.png) | [![Charm Light](docs/screenshots/charm-light.png)](docs/screenshots/charm-light.png) | [![Charm Dark](docs/screenshots/charm-dark.png)](docs/screenshots/charm-dark.png) |

Clique em uma imagem para visualizá-la em tamanho completo.

## Plataformas

| Plataforma | Situação |
| --- | --- |
| Linux | Desenvolvimento e validação automatizada no Arch Linux; registro desktop disponível. |
| Windows | Código específico e instruções de build disponíveis; homologação completa e instalador pendentes. |
| macOS | Ainda não homologado; compilação, integração nativa e empacotamento planejados. |

Não há instaladores oficiais ou binários de release disponíveis nesta versão de desenvolvimento.

## Compilar a partir do código-fonte

Utilize Rust **1.99.1**, a toolchain registrada no desenvolvimento, com Cargo, rustfmt e Clippy. O projeto usa Rust edition 2024 e mantém a resolução de dependências fixada. Consulte o [guia de compilação](docs/BUILD.md) para os requisitos de sistema.

Em uma cópia local:

```sh
cargo build --locked --release
cargo run --locked
```

Para abrir arquivos pelo terminal:

```sh
cargo run --locked -- notas.txt config.toml
```

Registro desktop opcional no Linux, por usuário:

```sh
bash scripts/register-desktop.sh
```

O script instala um executável compilado localmente e uma entrada desktop; não é um pacote oficial de release. Consulte o guia antes de modificar associações padrão.

## Desempenho e limitações

Leitura de arquivos, análise sintática e busca automática em documentos maiores usam threads auxiliares. Estatísticas em cache e índices esparsos reduzem processamentos repetidos. O realce de sintaxe recua para texto simples acima de seus limites; a busca continua completa.

O editor ainda realiza o layout integral do documento. Arquivos muito grandes podem causar pausas e maior consumo de memória. A leitura exige UTF-8; salvamento atômico, recuperação de falhas e restauração de sessão ainda não foram implementados. Consulte a [revisão de desempenho](docs/performance-review.md) para diagnósticos reproduzíveis e limites conhecidos.

## Desenvolvimento

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Diagnósticos de desempenho opcionais no Linux:

```sh
bash scripts/performance-review.sh --diagnostics
```

| Documentação | Finalidade |
| --- | --- |
| [Compilação](docs/BUILD.md) | Requisitos e instalação local |
| [Arquitetura](docs/ARCHITECTURE.md) | Módulos, fluxo de dados e restrições |
| [Desenvolvimento](docs/DEVELOPMENT.md) | Fluxo de trabalho e validação |
| [Histórico técnico](docs/development-history.pt-BR.md) | Etapas anteriores preservadas |
| [Roadmap](ROADMAP.md) | Recursos futuros e distribuição |
| [Changelog](CHANGELOG.md) | Alterações ainda não lançadas |
| [Contribuições](CONTRIBUTING.md) | Processo e restrições atuais |
| [Segurança](SECURITY.md) | Comunicação responsável de falhas |
| [Licenças de terceiros](THIRD_PARTY_LICENSES.md) | Checklist de dependências e recursos |

## Licença

Copyright 2026 Arkh-Tech.

O ArkhPad é licenciado sob a [Apache License, Version 2.0](LICENSE) (`Apache-2.0`). Consulte o [NOTICE](NOTICE) para atribuição. Componentes de terceiros mantêm suas respectivas licenças; consulte a [revisão de terceiros](THIRD_PARTY_LICENSES.md). A licença não concede direitos sobre marcas além das exceções previstas na seção 6.

<div align="center">
  <sub>Powered by <a href="https://arkhtech.com.br/">Arkh-Tech</a></sub>
</div>
