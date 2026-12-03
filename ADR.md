# ADR

## ADR-001: Só o controle das conversas

**Contexto.** O edit.r nasceu para controlar de longe as IAs que rodavam no PC e virou um faz-tudo: editor, terminal, git, voz, app de PC. Ficou difícil de manter e quase impossível de codar à mão (ver `docs/aprendizados.md` do `valb-mig/editr`).

**Decisão.** O puppet faz uma coisa: controlar remotamente, de vários aparelhos, as conversas das IAs que rodam nas máquinas. Listar, criar, apagar e escrever nas conversas.

**Consequências.** Editor, terminal, git, explorador de arquivos e afins ficam de fora. Toda funcionalidade nova responde primeiro: isso é controle de conversa?

## ADR-002: Nomes

**Contexto.** "puppet" era ao mesmo tempo o serviço e cada agente, o que confunde no código e na tela.

**Decisão.**

- **puppet**: cada agente (uma conversa de IA). Ganha apelido e aparência gerados a partir do id, como os do edit.r.
- **máquina**: cada computador com o serviço instalado.
- **puppeteer**: a página e quem a usa.
- **puppetnet**: a rede das máquinas, formada pela Tailscale.
- O comando instalado é `puppet`.

**Consequências.** No código, `Puppet` é uma conversa e `Machine` é um computador. O comando `puppet` colide com o do Puppet (gestão de configuração) numa máquina que tenha os dois.

## ADR-003: Uma página para a puppetnet inteira

**Contexto.** Cada máquina roda o serviço. Uma página por máquina obrigaria a instalar um PWA por máquina no celular.

**Decisão.** Todas as máquinas servem a mesma página, e ela fala direto com a API de cada máquina pela tailnet. O link único é um Tailscale Service (`puppet.<tailnet>.ts.net`) que qualquer máquina com o serviço pode atender; sem ele, vale o endereço da primeira máquina.

**Consequências.** Um PWA só, e uma máquina desligada não derruba as outras. Cada máquina aceita pedidos vindos da origem da página (CORS). Máquinas em versões diferentes convivem, então a API tem versão. A Tailscale precisa de MagicDNS e HTTPS ligados.

## ADR-004: Agentes pelo ACP

**Contexto.** O puppet deve controlar mais de uma IA sem conhecer cada uma.

**Decisão.** O serviço fala o Agent Client Protocol (v1) com cada agente: `session/new`, `session/list`, `session/load`, `session/resume`, `session/delete`. O Claude Code entra pelo adaptador oficial `@agentclientprotocol/claude-agent-acp`; o Gemini fala ACP direto; o Codex, pelo `codex-acp`.

**Consequências.** Uma IA nova é só um adaptador a mais. Cada agente declara o que suporta, e a página esconde o que ele não faz. O adaptador do Claude pede Node na máquina.

## ADR-005: Todas as conversas, não só as do puppet

**Contexto.** O puppet precisa alcançar toda conversa da máquina, inclusive a aberta num terminal. Um processo não pode escrever numa sessão que outro está rodando.

**Decisão.**

- Ler: pelo histórico em disco de cada agente (`~/.claude/projects` no Claude), acompanhando o arquivo enquanto ele cresce.
- Saber se está aberta: pelo registro de sessões vivas do Claude (`~/.claude/sessions`, com o pid e se está ocupada). Aberta por outro processo, a conversa fica só leitura no puppet.
- Escrever numa conversa parada ou aberta pelo puppet: pelo ACP, retomando a sessão.
- Escrever numa conversa rodando no terminal: pelos Channels do Claude Code. O serviço é um servidor MCP de canal de mão dupla, e o Claude é aberto com `--channels` (um apelido no shell cuida disso).

**Consequências.** Uma conversa de terminal aberta sem o canal só pode ser lida até parar. Os Channels são experimentais e só existem no Claude; outra IA no terminal fica só leitura até ter algo equivalente.

## ADR-006: Segurança em camadas

**Contexto.** A Tailscale já criptografa o caminho (WireGuard) e o `serve` põe HTTPS. O risco que sobra é de acesso: um aparelho da tailnet comprometido, um celular roubado, um token vazado.

**Decisão.**

1. Lista de acesso: só aparelhos pareados e o usuário dono da tailnet (identidade pela API local da Tailscale, `whois`). O resto é recusado antes de qualquer outra verificação.
2. Pareamento uma vez para a puppetnet inteira: a máquina mostra um QR ou código (`puppet pair`), ou um aparelho já pareado aprova. As máquinas dividem uma chave da puppetnet, e o token do aparelho vale em todas.
3. Segundo fator por passkey (WebAuthn), com TOTP como alternativa.
4. Tokens de vida curta, renovados, revogáveis pela página.

**Consequências.** Entrar numa máquina nova da puppetnet não pede pareamento de novo. Guardar e distribuir a chave da puppetnet entre as máquinas é parte do projeto.

## ADR-007: Stack

**Contexto.** O serviço roda em segundo plano em toda máquina; a página precisa ser leve e fácil de manter à mão.

**Decisão.**

- Serviço em Rust: `tokio`, `axum` (HTTP e WebSocket), `agent-client-protocol`, e `rust-embed` com a página dentro do executável. Tailscale pela API local (`whois`, `status`).
- PWA em Svelte 5 + Vite, estática, sem biblioteca de componentes.

**Consequências.** Um executável por máquina, sem runtime. A página é compilada antes do serviço e entra nele.
