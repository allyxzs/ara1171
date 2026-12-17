<p align="center"><img src="assets/demo.gif" alt="ARA 1171 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1171 logo" width="120"></p>

# ARA 1171 — Guía de Accesibilidad Física

**¿Este lugar es fácil de entrar, recorrer y usar? Una revisión en lenguaje sencillo, punto por punto.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1171/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1171 revisa un lugar punto por punto en lenguaje sencillo — entrada, pendiente de la rampa, ancho de puertas, baño, pavimento táctil, señalización — y lo convierte en una puntuación 0–100 con categorías llegada / circulación / servicios, fortalezas y barreras que cualquiera entiende.

- Panel plata-azul de círculos concéntricos con puntuación grande
- Barreras en lenguaje sencillo (ej.: rampa sobre 8,33%, puerta bajo 80 cm)
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código
- Interfaz trilingüe: inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada en localStorage.

## Interfaz

![ARA 1171](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Rust, standard library only — zero dependencies.

```bash
./bin/ara1171 demo
./bin/ara1171 assess exemplo/local.json
./bin/ara1171 grafico assets/grafico.svg
./bin/ara1171 serve   # http://127.0.0.1:11710
make check
```

## Demo determinista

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

## Entrada de ejemplo

Mira [`exemplo/`](exemplo/) — datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1171","porta":11710}` |
| GET | `/api/demo?lang=en|pt|es` | deterministic demo summary |
| POST | `/api/assess?lang=en|pt|es` | main analysis (JSON body; see exemplo/) |

## Pruebas

```bash
make check  # pruebas (incl. paridad EN/PT/ES) + diff del gráfico + demo + ejemplo
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:11710`, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar. Tus datos nunca salen de tu máquina.

## Límites honestos

Esta guía explica barreras en lenguaje sencillo. No sustituye una auditoría oficial de accesibilidad, una inspección de obra ni las normas técnicas aplicables; las medidas que introduces deciden la puntuación.

## Licencia

MIT © 2026 allyxzs
