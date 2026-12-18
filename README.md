[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 2011 — Drone Survey Planner

> Overlap today, no holes in the map tomorrow.

## What it does

Plans aerial survey grids: photo footprint, ground resolution, line spacing, photo count and flight time from altitude, camera field of view and overlaps.

Ground resolution assumes a 5472 px wide image; check your camera before trusting centimeters. Front overlap below 60% usually breaks photogrammetry stitching.

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## Inputs

| Field | | Demo value |
|---|---|---|
| `altitude_m` | Altitude | 80 m |
| `fov_deg` | Camera field of view | 70 ° |
| `overlap_pct` | Front overlap | 70 % |
| `side_overlap_pct` | Side overlap | 60 % |
| `speed_ms` | Flight speed | 8 m/s |
| `area_ha` | Area to map | 12 ha |

## Metrics

| Metric | | Demo result |
|---|---|---|
| `footprint_m` | Photo footprint width | 112.0 m |
| `gsd_cm` | Ground resolution (GSD) | 2.05 cm/px |
| `line_spacing_m` | Flight line spacing | 44.8 m |
| `photos` | Photos needed | 106  |
| `flight_min` | Flight time | 5.6 min |
| `score` | Survey score | 84.5 /100 |

## Demo (deterministic, offline)

```console
$ ./bin/ara2011 demo
footprint_m: 112.0 m
gsd_cm: 2.05 cm/px
line_spacing_m: 44.8 m
photos: 106
flight_min: 5.6 min
score: 84.5 /100
verdict: good
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

Zero dependencies, standard library only. The server binds **127.0.0.1:20110** only.

```console
./bin/ara2011 demo
./bin/ara2011 survey exemplo/cenario.json
./bin/ara2011 grafico assets/grafico.svg
./bin/ara2011 serve        # http://127.0.0.1:20110
./bin/ara2011 --version
```

## JSON API

- `GET /api/health` → `{"ok":true,"agente":"ara2011","porta":20110}`
- `GET /api/demo` → demo scenario result as JSON
- `POST /api/survey` → JSON body with the input fields above; missing fields use demo defaults, values are clamped to safe ranges

## Tests

`make check` runs the test suite (including trilingual EN/PT/ES checks), regenerates the chart and diffs it byte for byte, and runs the demo plus the main command on the example.

## Privacy

Local and private: no cloud, no telemetry, no external requests. Your scenario never leaves this machine.

## Honest limits

Planning estimate only; follow local drone regulation, altitude limits and airspace rules.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
