[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 2019 — Laboratório de Cozinha Robótica de Restaurante

![logo](assets/logo.svg)

**Estações em ritmo, segurança alimentar no comando.**

## O que faz

Testa estações de cozinha robótica por vazão, controle de temperatura, variação de tempo e higiene, achando o gargalo antes do serviço.

> Laboratório de planejamento de cozinha apenas: não substitui regulação de segurança alimentar, planos HACCP ou chef responsável.

Formato de entrada: JSON `{"items":[{"name": "...", `throughput_per_hour` (Vazão por hora), `temp_control_pct` (Controle de temperatura (%)), `timing_variance_s` (Variação de tempo (s)), `hygiene_pct` (Nota de higiene (%))}]}`. Each item gets a 0–100 score, a level (`strong`/`steady`/`review`), flags, and refeições estimadas por turno; the summary reports count, average, best item, items needing attention and total derived.

## Captura de tela

![print](assets/print.png)

## Demonstração (determinística, offline, dados fictícios)

```bash
./bin/ara2019 demo
./bin/ara2019 lab exemplo/items.json
./bin/ara2019 grafico assets/grafico.svg
./bin/ara2019 serve   # http://127.0.0.1:20190
./bin/ara2019 --version
```

```json
{
 "agent": "ara2019",
 "date": "2026-12-18",
 "items": [
  {
   "name": "Estação automática de fritura",
   "score": 85.0,
   "level": "strong",
   "derived": 576.0,
   "flags": [
    "strong"
   ]
  },
  {
   "name": "Braço de montagem de saladas",
   "score": 74.3,
   "level": "steady",
   "derived": 384.0,
   "flags": []
  },
  {
   "name": "Linha de cozimento de macarrão",
   "score": 82.8,
   "level": "strong",
   "derived": 480.0,
   "flags": [
    "strong"
   ]
  },
  {
   "name": "Robô de bar de café",
   "score": 73.4,
   "level": "steady",
   "derived": 304.0,
   "flags": []
  },
  {
   "name": "Retorno e triagem de louça",
   "score": 73.9,
   "level": "steady",
   "derived": 672.0,
   "flags": []
  }
 ],
 "summary": {
  "count": 5,
  "average": 77.9,
  "best": "Estação automática de fritura",
  "caution": 2,
  "total_derived": 2416.0
 }
}
```

## Gráfico de notas

![grafico](assets/grafico.svg)

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2019","porta":20190}`
- `GET /api/demo` → demo analysis JSON
- `POST /api/lab` with the input JSON above → analysis JSON

The web UI is fully trilingual (EN/PT/ES selector, preference saved in localStorage, English by default).

## Testes

```bash
make check
```

## Privacidade

Local e privado: o servidor escuta só em 127.0.0.1:20190, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão, zero dependências.

## Limites honestos

As notas são estimativas ponderadas transparentes das quatro entradas, não medições. Valores derivados são estimativas de planejamento; valide com dados reais e profissionais qualificados antes de agir.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
