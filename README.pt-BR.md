# ara1975 · Mushroom Foraging Safety Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Um diário da floresta para observações — nunca uma licença para comer.**

## O que faz

Pontua o quão completo está o registro de observação de um cogumelo silvestre (habitat, chapéu, lamelas, esporada, cheiro, checagem de sósias tóxicos, revisão de especialista, fotos), sinaliza sinais clássicos de perigo e lista o que ainda falta. Ele deliberadamente nunca identifica um cogumelo como comestível: o veredito é sempre não comer achados silvestres com base neste app.

## Demo (determinística, offline)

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

![Print](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1975 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1975 serve        # http://127.0.0.1:19750
./bin/ara1975 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1975","porta":19750}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/log` | cálculo principal, corpo JSON como `exemplo/find.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

**NUNCA coma um cogumelo silvestre com base neste app.** Ele não identifica espécies e nunca avalia comestibilidade — uma pontuação completa no diário não é prova de segurança. Muitas espécies mortais se parecem com comestíveis, e a intoxicação pode ser fatal ou destruir o fígado. A identificação exige um especialista local qualificado examinando o exemplar real pessoalmente. Na dúvida, descarte; se alguém pode ter comido um cogumelo silvestre e passa mal, procure emergência / centro de intoxicação imediatamente e guarde uma amostra.

## Licença

MIT © 2026 allyxzs.
