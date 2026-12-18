[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 2011 — Drone Survey Planner

> Sobreposição hoje, nenhum buraco no mapa amanhã.

## O que faz

Planeja grades de levantamento aéreo: pegada da foto, resolução no solo, espaçamento das linhas, número de fotos e tempo de voo a partir de altitude, campo de visão e sobreposições.

A resolução no solo assume imagem de 5472 px de largura; confira sua câmera antes de confiar nos centímetros. Sobreposição frontal abaixo de 60% costuma quebrar a costura da fotogrametria.

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## Entradas

| Campo | | Valor demo |
|---|---|---|
| `altitude_m` | Altitude | 80 m |
| `fov_deg` | Campo de visão da câmera | 70 ° |
| `overlap_pct` | Sobreposição frontal | 70 % |
| `side_overlap_pct` | Sobreposição lateral | 60 % |
| `speed_ms` | Velocidade de voo | 8 m/s |
| `area_ha` | Área a mapear | 12 ha |

## Métricas

| Métrica | | Resultado demo |
|---|---|---|
| `footprint_m` | Largura da pegada da foto | 112.0 m |
| `gsd_cm` | Resolução no solo (GSD) | 2.05 cm/px |
| `line_spacing_m` | Espaçamento das linhas | 44.8 m |
| `photos` | Fotos necessárias | 106  |
| `flight_min` | Tempo de voo | 5.6 min |
| `score` | Nota do levantamento | 84.5 /100 |

## Demo (determinística, offline)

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

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

Zero dependências, só biblioteca padrão. O servidor escuta só em **127.0.0.1:20110**.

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

## Testes

`make check` roda os testes (incluindo as conferências trilíngues EN/PT/ES), regenera o gráfico e compara byte a byte, e executa a demo e o comando principal no exemplo.

## Privacidade

Local e privado: sem nuvem, sem telemetria, sem requisições externas. Seu cenário nunca sai desta máquina.

## Limites honestos

Estimativa de planejamento; siga a regulamentação local de drones, limites de altitude e regras do espaço aéreo.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
