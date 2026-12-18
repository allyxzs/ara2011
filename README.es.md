[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 2011 — Drone Survey Planner

> Solape hoy, ningún hueco en el mapa mañana.

## Qué hace

Planifica cuadrículas de levantamiento aéreo: huella de la foto, resolución en el suelo, separación de líneas, número de fotos y tiempo de vuelo desde altitud, campo de visión y solapes.

La resolución en el suelo asume una imagen de 5472 px de ancho; revisa tu cámara antes de confiar en los centímetros. Un solape frontal bajo el 60% suele romper la costura de la fotogrametría.

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## Entradas

| Campo | | Valor demo |
|---|---|---|
| `altitude_m` | Altitud | 80 m |
| `fov_deg` | Campo de visión | 70 ° |
| `overlap_pct` | Solape frontal | 70 % |
| `side_overlap_pct` | Solape lateral | 60 % |
| `speed_ms` | Velocidad de vuelo | 8 m/s |
| `area_ha` | Área a mapear | 12 ha |

## Métricas

| Métrica | | Resultado demo |
|---|---|---|
| `footprint_m` | Ancho de huella | 112.0 m |
| `gsd_cm` | Resolución en suelo (GSD) | 2.05 cm/px |
| `line_spacing_m` | Separación de líneas | 44.8 m |
| `photos` | Fotos necesarias | 106  |
| `flight_min` | Tiempo de vuelo | 5.6 min |
| `score` | Nota del levantamiento | 84.5 /100 |

## Demo (determinista, sin conexión)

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

## Captura de pantalla

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

Cero dependencias, solo biblioteca estándar. El servidor escucha solo en **127.0.0.1:20110**.

```console
./bin/ara2011 demo
./bin/ara2011 survey exemplo/cenario.json
./bin/ara2011 grafico assets/grafico.svg
./bin/ara2011 serve        # http://127.0.0.1:20110
./bin/ara2011 --version
```

## API JSON

- `GET /api/health` → `{"ok":true,"agente":"ara2011","porta":20110}`
- `GET /api/demo` → demo scenario result as JSON
- `POST /api/survey` → JSON body with the input fields above; missing fields use demo defaults, values are clamped to safe ranges

## Pruebas

`make check` ejecuta las pruebas (incluidas las comprobaciones trilingües EN/PT/ES), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el comando principal en el ejemplo.

## Privacidad

Local y privado: sin nube, sin telemetría, sin peticiones externas. Tu escenario nunca sale de esta máquina.

## Límites honestos

Estimación de planificación; sigue la regulación local de drones, límites de altitud y reglas del espacio aéreo.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
