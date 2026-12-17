<p align="center"><img src="assets/demo.gif" alt="ARA 1339 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1339 logo" width="120"></p>

# ARA 1339 — Taller de Poesía

**Un taller de poesía lambe-lambe: briefs de proyecto generados por semilla y pegados en el muro, análisis de versos y un plan para hacerlo real — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1339/actions/workflows/ci.yml/badge.svg)

> ARA 1339 · Ateliê de Poesia — cria projetos inspirados em poesia (família ARA 13xx)

## Qué hace

ARA 1339 convierte una semilla numérica en un brief completo de proyecto poético — tema, forma, restricción creativa, materiales y primeros pasos — con un PRNG propio y determinista (misma semilla, mismo proyecto, siempre). También analiza tus versos: conteo aproximado de sílabas por línea, esquema de rimas detectado por las terminaciones (AABB, ABAB, …), nota de regularidad rítmica y clase de métrica, además de un plan de proyecto en cuatro etapas (recoger → borrador → producir → compartir) con listas de verificación y presupuesto de días.

- Generador de brief por semilla (PRNG xorshift64*, sin crates): tema, forma, restricción, 3 materiales, 4 pasos, meta de versos, días
- Analizador de versos: sílabas, esquema de rimas, ritmo 0–100, métrica — heurísticas, etiquetadas con honestidad
- Plan de proyecto con etapas y lista de verificación interactiva
- Interfaz de muro lambe-lambe en amarillo neón, tipografía enorme, trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1339](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1339 demo
./bin/ara1339 studio exemplo/projeto.json
./bin/ara1339 grafico assets/grafico.svg
./bin/ara1339 serve   # http://127.0.0.1:13390
make check
```

Añade `--lang pt` o `--lang es` a `demo` / `studio` para salida en portugués o español.

## Demo determinista

Semilla fija 1339, poema ficticio fijo, fecha de referencia 2026-12-17, totalmente sin conexión:

```text
ARA 1339 — Taller de Poesía (demo, 2026-12-17)
seed 1339 · tema: trenes que nunca llegan · forma: soneto, roto a propósito
restricción: un verbo por verso
materiales: aguada de acuarela; papel cartel amarillo; páginas de periódico viejo
pasos:
  1. corta cada tercera palabra y mira qué sobrevive
  2. intercambia el primer y el último verso
  3. fotografía el muro a tres horas
  4. prueba un cartel antes de la tirada completa
esquema de rimas AABB · ritmo 93/100 · media de 7.75 sílabas/verso (medium)
plan: gather 2d -> draft 4d -> make 4d -> share 4d · 13 versos en 14 días
```

## Ejemplo de entrada

Mira [`exemplo/projeto.json`](exemplo/projeto.json) — datos ficticios y fijos:

```json
{"seed": 1339, "verses": ["we paste the poem on the wall", "..."]}
```

También acepta una única cadena `"poem": "línea1\nlínea2"` en lugar de `verses`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1339","porta":13390}` |
| GET | `/api/demo` | brief + análisis de versos + plan de la demo determinista |
| POST | `/api/studio` | `{"seed":1339,"verses":[...]}` → brief, análisis y plan |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:13390`, sin conexión, sin telemetría, sin CDN y sin nube. Tus poemas nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

El conteo de sílabas y la detección de rimas son **heurísticas** basadas en grupos de vocales y terminaciones de palabras — aproximaciones útiles, no fonética, y fallarán en palabras como "poetry" o rimas imperfectas. El poema y el brief de la demo son ficticios. Si pegas carteles de verdad, respeta las normas locales sobre muros públicos.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
