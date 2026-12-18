[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 2019 — Laboratorio de Cocina Robótica de Restaurante

![logo](assets/logo.svg)

**Estaciones en ritmo, seguridad alimentaria al mando.**

## Qué hace

Prueba estaciones de cocina robótica por rendimiento, control de temperatura, variación de tiempo e higiene, hallando el cuello de botella antes del servicio.

> Laboratorio de planificación de cocina solamente: no sustituye regulación de seguridad alimentaria, planes HACCP ni chef responsable.

Formato de entrada: JSON `{"items":[{"name": "...", `throughput_per_hour` (Rendimiento por hora), `temp_control_pct` (Control de temperatura (%)), `timing_variance_s` (Variación de tiempo (s)), `hygiene_pct` (Nota de higiene (%))}]}`. Each item gets a 0–100 score, a level (`strong`/`steady`/`review`), flags, and cubiertos estimados por turno; the summary reports count, average, best item, items needing attention and total derived.

## Captura de pantalla

![print](assets/print.png)

## Demostración (determinística, sin conexión, datos ficticios)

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
   "name": "Estación automática de fritura",
   "score": 85.0,
   "level": "strong",
   "derived": 576.0,
   "flags": [
    "strong"
   ]
  },
  {
   "name": "Brazo de montaje de ensaladas",
   "score": 74.3,
   "level": "steady",
   "derived": 384.0,
   "flags": []
  },
  {
   "name": "Línea de cocción de fideos",
   "score": 82.8,
   "level": "strong",
   "derived": 480.0,
   "flags": [
    "strong"
   ]
  },
  {
   "name": "Robot de barra de café",
   "score": 73.4,
   "level": "steady",
   "derived": 304.0,
   "flags": []
  },
  {
   "name": "Retorno y clasificación de vajilla",
   "score": 73.9,
   "level": "steady",
   "derived": 672.0,
   "flags": []
  }
 ],
 "summary": {
  "count": 5,
  "average": 77.9,
  "best": "Estación automática de fritura",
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

## Pruebas

```bash
make check
```

## Privacidad

Local y privado: el servidor escucha solo en 127.0.0.1:20190, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias.

## Límites honestos

Las notas son estimaciones ponderadas transparentes de las cuatro entradas, no mediciones. Los valores derivados son estimaciones de planificación; valida con datos reales y profesionales cualificados antes de actuar.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
