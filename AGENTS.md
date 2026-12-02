# ArkhPad — Padrão de desenvolvimento

## Stack obrigatória

- Rust edition 2024 (não confundir com versão do compilador).
- eframe = "=0.37.0"; egui 0.37.0 via `eframe::egui`.
- rfd = "=0.18.0".
- Não atualizar, reduzir ou adicionar dependências sem autorização do responsável.
- Manter Cargo.lock no Git. Conferir a versão efetiva de egui no lockfile/`cargo tree`.
- Se a versão efetiva divergir da base aprovada, informar antes de alterar o lockfile.
- Não executar `cargo update` como rotina. Mudanças de resolução exigem revisão.

## Compatibilidade de API

- Consultar documentação ou código-fonte da versão exata antes de introduzir ou alterar chamadas.
- Referências: https://docs.rs/eframe/0.37.0/eframe/ ; https://docs.rs/egui/0.37.0/egui/ ; https://docs.rs/rfd/0.18.0/rfd/ .
- Preferir o código funcional já validado e evitar exemplos de outras versões ou de `latest`.
- Conferir assinaturas, tipos, imports e depreciações. Exemplos já identificados: `App::ui`, `egui::Panel`, `TextEdit::frame(egui::Frame::NONE)`, `Id::unique` e conversão de `CharIndex` para `usize` com `.into()`.
- Não declarar compilação ou testes bem-sucedidos sem executá-los de fato.

## Arquitetura e identidade

- Preservar módulos app, editor, services, themes e ui; manter main.rs focado na inicialização.
- Preservar proteção contra alterações não salvas e comportamento existente.
- Arkh Dark: fundo #101010, superfícies #181818, texto #E5E5E5, destaque #22C55E.
- Arkh Light: fundo #FFFFFF, superfícies #F5F5F5, texto #171717, destaque #15803D.
- Charm Light: fundo #FFF9FA, superfícies #F3E8EF, texto #302830, destaque #82445F, seleção #EED4E3, bordas #D6C2CE, hover #E9D9E6.
- Charm Dark: fundo #19151B, superfícies #251E28, texto #EDE4EC, destaque #D99AB9, seleção #503347, bordas #3C2F40, hover #382A3B.
- Manter somente as famílias oficiais Arkh e Charm, organizadas por família no menu Exibir; Arkh Dark permanece padrão. Dracula e Darcula foram removidos por decisão do responsável.
- Preservar o ícone verde aprovado, integração Linux e compatibilidade Windows. Manter seleção, destaques da busca, hover e checkbox legíveis em todos os temas.
- Priorizar editor leve, sem funcionalidades de IDE não solicitadas.

## Entregas incrementais

- Usar a última versão validada pelo usuário, incluindo correções manuais e `cargo fmt`.
- Se a base local não estiver disponível, explicitar a limitação e solicitar fontes/diff quando necessário para um patch confiável.
- Entregar `.patch` Git incremental (`git diff --binary` quando houver binários), não ZIP por padrão.
- Não sobrescrever alterações locais nem modificar arquivos sem necessidade.
- Testar `git apply --check` sobre a base disponível; indicar qual base foi usada.
- Incluir descrição, arquivos afetados, instruções de aplicação, testes e limitações.

## Compatibilidade de patches com rustfmt

- Gerar patches sobre a última base real validada pelo usuário, preferencialmente o ZIP exportado **depois** de `cargo fmt --all` e das correções locais. Não reconstruir a base a partir de patches antigos quando houver uma fonte mais recente.
- Registrar, quando disponíveis, `rustc --version`, `rustfmt --version` e o commit de origem (`git rev-parse HEAD`, se houver Git). Preservar `rustfmt.toml` ou `.rustfmt.toml`, se existirem, e usar a mesma configuração e versão do formatador da base. Não alterar a toolchain nem as regras de formatação sem autorização.
- Preservar uma cópia intacta dos arquivos exportados como base do diff. Trabalhar em uma cópia separada; formatar os arquivos modificados com a mesma toolchain/configuração antes de gerar o patch. Não incluir reformatações alheias à tarefa.
- Gerar o patch com `git diff --binary` a partir dessa base, incluindo arquivos novos quando necessários. Manter alterações pontuais, com contexto suficiente e estável; não usar patches sem contexto como solução padrão.
- Validar `git diff --check`, `git apply --check`, aplicação e reversão em uma cópia limpa da base original. Se o rustfmt estiver disponível na versão correta, testar também a aplicação em uma cópia formatada da base. Registrar quais verificações foram realmente executadas.
- Se a versão/configuração exata do rustfmt não estiver disponível, não afirmar que o patch é imune a diferenças de formatação. Para mudanças propensas a conflitos, entregar também um gerador local de patch (Python 3 ou ferramenta equivalente), capaz de usar o conteúdo real do projeto e o rustfmt local quando necessário.
- O gerador local deve reconhecer apenas os trechos esperados, tolerando diferenças de espaços e quebras de linha fora de literais e comentários, preservar alterações não relacionadas, rejeitar correspondências ausentes ou ambíguas e interromper se detectar divergências semânticas nos trechos relevantes. Não fazer substituições globais indiscriminadas.
- O gerador deve produzir um `.patch` incremental sem modificar os arquivos originais, formatando somente cópias temporárias quando necessário; verificar a aplicação com `git apply --check` contra o projeto local antes de disponibilizar o resultado. Se a mudança já estiver aplicada, informar isso sem duplicá-la.
- Não usar `--reject`, `--unidiff-zero`, remoção de contexto, sobrescrita integral de arquivos ou descarte de alterações locais como solução automática de conflitos. `git apply --ignore-space-change --check` pode auxiliar no diagnóstico de diferenças de espaços, mas não garante compatibilidade com quebras de linha diferentes e não substitui a revisão da base.
- Priorizar a aplicação com `git apply --check` seguida de `git apply`; caso a validação falhe, usar o gerador local ou solicitar somente os arquivos afetados atualizados. Nunca forçar a aplicação.

## Validação

Executar, quando houver toolchain e dependências disponíveis:

```sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Caso seja preciso formatar, executar `cargo fmt --all` antes das verificações.
Validar interface e regressões com `cargo run --locked` no ambiente gráfico.
Se Cargo.lock estiver ausente ou precisar de ajuste pelas versões fixadas, revisar e gerar a resolução antes de usar --locked; não atualizar dependências silenciosamente.
Se algum comando não puder ser executado, informar o motivo e deixar a validação pendente.
