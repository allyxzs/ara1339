<p align="center"><img src="assets/demo.gif" alt="ARA 1339 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1339 logo" width="120"></p>

# ARA 1339 — Ateliê de Poesia

**Um ateliê de poesia lambe-lambe: briefs de projeto gerados por seed e colados no muro, análise de versos e um plano para tirar do papel — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1339/actions/workflows/ci.yml/badge.svg)

> ARA 1339 · Ateliê de Poesia — cria projetos inspirados em poesia (família ARA 13xx)

## O que faz

O ARA 1339 transforma uma seed numérica num brief completo de projeto poético — tema, forma, restrição criativa, materiais e primeiros passos — com PRNG próprio e determinístico (mesma seed, mesmo projeto, sempre). Também analisa seus versos: contagem aproximada de sílabas por linha, esquema de rimas detectado pelas terminações (AABB, ABAB, …), nota de regularidade rítmica e classe de métrica, além de um plano de projeto em quatro etapas (coletar → rascunhar → produzir → compartilhar) com checklists e orçamento de dias.

- Gerador de brief por seed (PRNG xorshift64*, sem crates): tema, forma, restrição, 3 materiais, 4 passos, meta de versos, dias
- Analisador de versos: sílabas, esquema de rimas, ritmo 0–100, métrica — heurísticas, rotuladas com honestidade
- Plano de projeto com etapas e checklist interativo
- Interface de muro lambe-lambe em amarelo neon, tipografia enorme, trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1339](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1339 demo
./bin/ara1339 studio exemplo/projeto.json
./bin/ara1339 grafico assets/grafico.svg
./bin/ara1339 serve   # http://127.0.0.1:13390
make check
```

Adicione `--lang pt` ou `--lang es` a `demo` / `studio` para saída em português ou espanhol.

## Demo determinística

Seed fixa 1339, poema fictício fixo, data de referência 2026-12-17, totalmente offline:

```text
ARA 1339 — Ateliê de Poesia (demo, 2026-12-17)
seed 1339 · tema: trens que nunca chegam · forma: soneto, quebrado de propósito
restrição: um verbo por verso
materiais: aguada de aquarela; papel cartaz amarelo; páginas de jornal velho
passos:
  1. corte cada terceira palavra e veja o que sobra
  2. troque o primeiro e o último verso
  3. fotografe o muro em três horários
  4. teste um cartaz antes da tiragem toda
esquema de rimas AABB · ritmo 93/100 · média de 7.75 sílabas/verso (medium)
plano: gather 2d -> draft 4d -> make 4d -> share 4d · 13 versos em 14 dias
```

## Exemplo de entrada

Veja [`exemplo/projeto.json`](exemplo/projeto.json) — dados fictícios e fixos:

```json
{"seed": 1339, "verses": ["we paste the poem on the wall", "..."]}
```

Também aceita uma única string `"poem": "linha1\nlinha2"` no lugar de `verses`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1339","porta":13390}` |
| GET | `/api/demo` | brief + análise de versos + plano da demo determinística |
| POST | `/api/studio` | `{"seed":1339,"verses":[...]}` → brief, análise e plano |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:13390`, offline, sem telemetria, sem CDN e sem nuvem. Seus poemas nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

A contagem de sílabas e a detecção de rimas são **heurísticas** baseadas em grupos de vogais e terminações de palavras — aproximações úteis, não fonética, e vão errar em palavras como "poetry" ou rimas imperfeitas. O poema e o brief da demo são fictícios. Se for colar cartazes de verdade, respeite as regras locais sobre muros públicos.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
