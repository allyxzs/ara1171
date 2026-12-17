<p align="center"><img src="assets/demo.gif" alt="ARA 1171 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1171 logo" width="120"></p>

# ARA 1171 — Guia de Acessibilidade Física

**Este lugar é fácil de entrar, circular e usar? Uma checagem em linguagem simples, ponto a ponto.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1171/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1171 checa um lugar ponto a ponto em linguagem simples — entrada, inclinação da rampa, largura das portas, banheiro, piso tátil, sinalização — e transforma em pontuação 0–100 com categorias chegada / circulação / serviços, pontos fortes e barreiras que qualquer pessoa entende.

- Dashboard prata-azul de círculos concêntricos com pontuação grande
- Barreiras em linguagem simples (ex.: rampa acima de 8,33%, porta abaixo de 80 cm)
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código
- Interface trilíngue: inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva em localStorage.

## Interface

![ARA 1171](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Rust, standard library only — zero dependencies.

```bash
./bin/ara1171 demo
./bin/ara1171 assess exemplo/local.json
./bin/ara1171 grafico assets/grafico.svg
./bin/ara1171 serve   # http://127.0.0.1:11710
make check
```

## Demo determinística

```text
ARA 1171 — Physical Accessibility Guide (demo, 2026-12-17)
Community library — 92/100 · Welcoming place
  Arrival: 100%
  Circulation: 100%
  Services: 73%
  ✓ Reserved parking near the entrance
  ✓ Step-free entrance: wheelchairs, walkers and strollers can get in
  ✓ Gentle ramp, within the comfortable limit (up to 8.33%)
  ✓ Wide doors (80 cm or more)
  ✓ No mandatory stairs inside (ground floor or lift)
  ✓ Accessible toilet
  ✓ Clear, large signage
  ⚠ No tactile paving for blind or low-vision people
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1171","porta":11710}` |
| GET | `/api/demo?lang=en|pt|es` | deterministic demo summary |
| POST | `/api/assess?lang=en|pt|es` | main analysis (JSON body; see exemplo/) |

## Testes

```bash
make check  # testes (incl. paridade EN/PT/ES) + diff do gráfico + demo + exemplo
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:11710`, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão. Seus dados nunca saem da sua máquina.

## Limites honestos

Este guia explica barreiras em linguagem simples. Não substitui auditoria oficial de acessibilidade, vistoria de obra nem as normas técnicas aplicáveis; as medidas que você informa decidem a pontuação.

## Licença

MIT © 2026 allyxzs
