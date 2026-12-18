# ara1975 · Mushroom Foraging Safety Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Un diario del bosque para observaciones — nunca un permiso para comer.**

## Qué hace

Puntúa qué tan completo está el registro de observación de un hongo silvestre (hábitat, sombrero, láminas, esporada, olor, revisión de sosias tóxicos, revisión de un experto, fotos), señala signos clásicos de peligro y lista lo que aún falta. Deliberadamente nunca identifica un hongo como comestible: el veredicto es siempre no comer hallazgos silvestres basándose en esta app.

## Demo (determinista, sin conexión)

```bash
./bin/ara1975 demo
./bin/ara1975 log exemplo/find.json
```

```json
{
  "completeness_pct": 90,
  "risk_level": "unverified",
  "red_flags": 0,
  "missing_checks": ["missing_expert"],
  "verdict": "never_eat_on_app_advice",
  "edibility": "not_assessed",
  "warnings": ["never_eat", "expert_local", "toxic_lookalikes"]
}
```

![Captura](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1975 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1975 serve        # http://127.0.0.1:19750
./bin/ara1975 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1975","porta":19750}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/log` | cálculo principal, cuerpo JSON como `exemplo/find.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

**NUNCA comas un hongo silvestre basándote en esta app.** No puede identificar especies y nunca evalúa la comestibilidad: una puntuación completa en el diario no es prueba de seguridad. Muchas especies mortales se parecen a las comestibles, y la intoxicación puede ser fatal o destruir el hígado. La identificación requiere un experto local cualificado que examine el ejemplar real en persona. Ante la duda, deséchalo; si alguien pudo haber comido un hongo silvestre y se siente mal, busca urgencias / control de intoxicaciones de inmediato y guarda una muestra.

## Licencia

MIT © 2026 allyxzs.
