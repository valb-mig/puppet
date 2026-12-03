# puppet

Serviço em Rust (`src/`) com a página em Svelte 5 (`web/`) embutida no executável. As decisões estão em `ADR.md`; as regras de código, commit e repositório vêm dos protocolos do data.cortex.

## Comandos

- `puppet`: mostra o link da tailnet, o QR code e se o serviço está rodando. `puppet serve` sobe o serviço.
- `just dev`: serviço (`cargo run -- serve`, porta 7330) e página (`pnpm -C web dev`, com proxy para `/api`).
- `just check`: tipos da página e `cargo check`. É o que o CI roda; passa antes de todo commit.
- `just build`: página e executável de release.
- `just install`: reinstala o `puppet.service` com a versão atual. Reiniciar o serviço derruba o adaptador ACP e os turnos em andamento.
- `just sweep`: apaga builds com mais de 14 dias em `target/`.

## Antes do commit

O usuário valida no link da tailnet (`https://<máquina>.<tailnet>.ts.net:7330`), depois de `just install`. Commit só depois do ok dele.

## Testar à mão

- Mensagens, criar e apagar: só em conversas descartáveis numa pasta de `/tmp`. Nunca escrever nem apagar conversas reais do usuário.
- API sem mexer no serviço: `PUPPET_PORT=<porta livre> ./target/debug/puppet serve`.
- Prints que vão a público (README, social card): de uma instância com `CLAUDE_CONFIG_DIR` apontando para dados de demonstração. A lista real tem títulos de trabalho do usuário.

## Onde fica o quê

- `src/core/`: domínio sem bibliotecas: puppet, conversa, as portas `Source` e `Agent` e as regras em `control.rs`.
- `src/infra/claude/`: lê `~/.claude` (históricos, sessões vivas, imagens) e apaga conversas.
- `src/infra/acp/`: fala ACP com o adaptador do Claude (`claude-agent-acp`).
- `src/infra/http/`: rotas axum, página embutida, imagens reduzidas, espera longa.
- `web/src/`: lista, conversa e novo puppet; `outbox.svelte.ts` é a fila sem rede e `route.svelte.ts` cuida do voltar do celular.
