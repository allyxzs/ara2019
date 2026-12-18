[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 2019 — Restaurant Robot Kitchen Lab

![logo](assets/logo.svg)

**Stations in rhythm, food safety in charge.**

## What it does

Tests robot kitchen stations by throughput, temperature control, timing variance and hygiene, finding the bottleneck before service.

> Kitchen planning lab only: it does not replace food-safety regulation, HACCP plans or a responsible chef.

Input format: JSON `{"items":[{"name": "...", `throughput_per_hour` (Throughput per hour), `temp_control_pct` (Temperature control (%)), `timing_variance_s` (Timing variance (s)), `hygiene_pct` (Hygiene score (%))}]}`. Each item gets a 0–100 score, a level (`strong`/`steady`/`review`), flags, and estimated covers per shift; the summary reports count, average, best item, items needing attention and total derived.

## Screenshot

![print](assets/print.png)

## Demo (deterministic, offline, fictional data)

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
   "name": "Automated fry station",
   "score": 85.0,
   "level": "strong",
   "derived": 576.0,
   "flags": [
    "strong"
   ]
  },
  {
   "name": "Salad assembly arm",
   "score": 74.3,
   "level": "steady",
   "derived": 384.0,
   "flags": []
  },
  {
   "name": "Noodle cooker line",
   "score": 82.8,
   "level": "strong",
   "derived": 480.0,
   "flags": [
    "strong"
   ]
  },
  {
   "name": "Coffee bar robot",
   "score": 73.4,
   "level": "steady",
   "derived": 304.0,
   "flags": []
  },
  {
   "name": "Dish return and sorting",
   "score": 73.9,
   "level": "steady",
   "derived": 672.0,
   "flags": []
  }
 ],
 "summary": {
  "count": 5,
  "average": 77.9,
  "best": "Automated fry station",
  "caution": 2,
  "total_derived": 2416.0
 }
}
```

## Score chart

![grafico](assets/grafico.svg)

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2019","porta":20190}`
- `GET /api/demo` → demo analysis JSON
- `POST /api/lab` with the input JSON above → analysis JSON

The web UI is fully trilingual (EN/PT/ES selector, preference saved in localStorage, English by default).

## Tests

```bash
make check
```

## Privacy

Local and private: the server binds only to 127.0.0.1:20190, no external network, no CDN, no telemetry, standard library only, zero dependencies.

## Honest limits

Scores are transparent weighted estimates from the four inputs, not measurements. Derived values are planning estimates; validate with real data and qualified professionals before acting.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
