<p align="center"><img src="web/public/icon.svg" width="96" alt="Ícone do puppet: um bichinho roxo de olhos brancos preso por três fios"></p>

<h1 align="center">puppet</h1>

<p align="center"><a href="https://github.com/valb-mig/puppet/actions/workflows/ci.yml"><img src="https://github.com/valb-mig/puppet/actions/workflows/ci.yml/badge.svg" alt="CI"></a> <a href="https://github.com/valb-mig/puppet/releases/latest"><img src="https://img.shields.io/github/v/release/valb-mig/puppet" alt="Última release"></a></p>

<p align="center">Controle das conversas das suas IAs, de qualquer aparelho. Cada máquina roda o serviço, e uma página só, instalável como app, alcança todas elas pela sua rede Tailscale.</p>

## O que faz

<p align="center">
  <img src="docs/images/lista.webp" width="280" alt="Lista de puppets: os ativos no topo, trabalhando ou abertos, e os recentes com projeto, título e há quanto tempo">
  <img src="docs/images/conversa.webp" width="280" alt="Conversa de um puppet: mensagem em bolha, respostas em Markdown e as ferramentas agrupadas em passos">
</p>

- Lista as conversas do Claude Code da máquina. Cada uma vira um puppet, com apelido e cara próprios.
- Abre a conversa e acompanha ao vivo: suas mensagens, as respostas em Markdown e as ferramentas usadas.
- Escreve nas conversas paradas, cria conversas novas numa pasta da máquina, responde aos pedidos de permissão e para o turno.
- Apaga uma conversa arrastando a linha para o lado, com confirmação.
- Guarda o rascunho de cada conversa e segura as mensagens numa fila quando a rede cai, mandando quando ela volta.
- Manda imagens (comprimidas no aparelho) e mostra as da conversa em miniaturas reduzidas pelo serviço, para gastar pouco no 4G.
- Conversa aberta em outro lugar (terminal, outro app) fica só leitura.

## Instalar

Requisitos:

- Linux x86_64 com systemd.
- Node.js 22 ou mais novo: o adaptador ACP do Claude roda nele.
- Claude Code instalado e logado: o puppet usa o mesmo login e o mesmo histórico de `~/.claude`.
- Tailscale com MagicDNS e HTTPS ligados, para abrir do celular.

```sh
curl -fsSL https://github.com/valb-mig/puppet/releases/latest/download/install.sh | bash
```

O instalador baixa a última release, põe o executável em `~/.local/bin/puppet`, sobe o serviço `puppet.service` do systemd do usuário e publica o painel na sua tailnet. No fim ele mostra o link (`https://<máquina>.<tailnet>.ts.net:7330`): abra no celular e use "Adicionar à tela inicial" para ter o app. Rodar de novo atualiza.

Para ver o link de novo, com o QR code para apontar a câmera do celular, rode `puppet` no terminal. `puppet serve` é o que o serviço roda.

Pelo código, com Rust (`cargo`) e `pnpm`, o mesmo instalador compila em vez de baixar:

```sh
git clone https://github.com/valb-mig/puppet.git
cd puppet
./deploy/install.sh
```

O serviço escuta só em `127.0.0.1`. `PUPPET_PORT` troca a porta e `PUPPET_CLAUDE` troca o comando do adaptador ACP do Claude (o padrão é `npx -y @agentclientprotocol/claude-agent-acp`).

## Desenvolvimento

```sh
just dev     # serviço e página com recarga
just check   # tipos da página e do serviço
just build   # página embutida no executável de release
```

As decisões de arquitetura estão em [ADR.md](ADR.md).

## Licença

[MIT](LICENSE)
