//! Local-only HTTP handling: JSON API + trilingual page.
use crate::json::parse_numbers;
use crate::nucleo::{result_json, AGENT, PORT};

pub const PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2011 — Drone Survey Planner</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1000px 500px at 80% -10%,#f8717133,transparent),#07090f;color:#e5e7eb}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(26px,4vw,44px);margin:4px 0}.tag{color:#f87171;font-weight:700;letter-spacing:.14em;font-size:12px}
.slogan{font-size:clamp(16px,2.4vw,22px);color:#cbd5e1;max-width:760px}.about{color:#94a3b8;max-width:820px;line-height:1.55}
.langs{display:flex;gap:6px}.langs button,.pill{background:#ffffff14;border:1px solid #ffffff2a;color:#e5e7eb;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:700}
.langs button.on{background:#f87171;color:#0b0f16;border-color:#f87171}.grid{display:grid;gap:16px;margin-top:18px}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:22px;padding:18px;backdrop-filter:blur(10px);box-shadow:0 18px 50px #0008}
.hero svg{width:100%;height:auto;display:block;border-radius:16px}h2{margin:0 0 12px;font-size:18px}
.fields{display:grid;gap:12px}label{display:block;font-size:13px;color:#cbd5e1}label b{color:#fff;float:right;font-variant-numeric:tabular-nums}
input[type=range]{width:100%;accent-color:#f87171}.btns{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.pill:hover{border-color:#f87171}.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.metric{background:#00000038;border:1px solid #ffffff1a;border-radius:16px;padding:14px}.metric .v{font-size:30px;font-weight:800;color:#f87171;font-variant-numeric:tabular-nums}
.metric .k{color:#94a3b8;font-size:13px;margin-top:4px}.verdict{margin-top:14px;padding:14px;border-radius:16px;background:#f8717122;border:1px solid #f8717166;font-size:18px;font-weight:700}
.notes li{margin:8px 0;color:#cbd5e1;line-height:1.5}.disc{color:#fbbf24}.foot{color:#64748b;font-size:13px;margin:20px 0;line-height:1.6}
.grid{grid-template-columns:340px 1fr}.hero{grid-column:2}.inputs{grid-row:span 2}.results{grid-column:2}@media(max-width:820px){.grid{grid-template-columns:1fr!important}.hero,.inputs,.results{grid-column:1/-1!important;grid-row:auto!important}}
</style></head><body><div class="wrap">
<header><div><div class="tag">ARA 2011 · 20XX AUTONOMOUS FUTURES</div><h1>Drone Survey Planner</h1><div class="slogan" data-i="slogan"></div></div>
<div class="langs"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></header>
<p class="about" data-i="about"></p>
<main class="grid">
<section class="card hero"><svg viewBox="0 0 640 240" role="img" aria-label="survey grid overlay"><rect width="640" height="240" rx="18" fill="#1a0707"/><rect x="60" y="30" width="520" height="180" fill="#f87171" opacity=".08"/><path d="M80 30 L80 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M140 30 L140 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M200 30 L200 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M260 30 L260 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M320 30 L320 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M380 30 L380 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M440 30 L440 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M500 30 L500 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M560 30 L560 210" stroke="#f87171" stroke-width="2" opacity=".5"/><path d="M60 50 L580 50" stroke="#f87171" stroke-width="2" opacity=".35"/><path d="M60 90 L580 90" stroke="#f87171" stroke-width="2" opacity=".35"/><path d="M60 130 L580 130" stroke="#f87171" stroke-width="2" opacity=".35"/><path d="M60 170 L580 170" stroke="#f87171" stroke-width="2" opacity=".35"/><path d="M60 210 L580 210" stroke="#f87171" stroke-width="2" opacity=".35"/><path d="M80 50 L560 50 L560 90 L80 90 L80 130 L560 130 L560 170 L80 170" stroke="#fff" stroke-width="3" fill="none" stroke-dasharray="10 7"/><g transform="translate(470 52)"><rect x="-26" y="-6" width="52" height="12" rx="6" fill="#f87171"/><circle cx="-30" cy="-12" r="11" fill="none" stroke="#fff" stroke-width="3"/><circle cx="30" cy="-12" r="11" fill="none" stroke="#fff" stroke-width="3"/><circle r="8" fill="#fff"/></g><text x="66" y="232" fill="#fecaca" font-size="16" font-family="monospace">OVERLAP 70% / 60%</text></svg><p class="foot" data-i="live"></p></section>
<section class="card inputs"><h2 data-i="inputs"></h2><div class="fields" id="fields"></div>
<div class="btns"><button class="pill" id="b-demo" data-i="demo"></button><button class="pill" id="b-cautious" data-i="cautious"></button><button class="pill" id="b-bold" data-i="bold"></button></div></section>
<section class="card results"><h2 data-i="results"></h2><div class="metrics" id="metrics"></div><div class="verdict" id="verdict"></div></section>
<section class="card notes"><h2 data-i="notes"></h2><ul><li data-i="note1"></li><li data-i="note2"></li><li class="disc" data-i="disc"></li></ul></section>
</main><footer class="foot"><span data-i="footer"></span><br><span data-i="api"></span></footer></div>
<script>
var I18N={"en": {"inputs": "Scenario inputs", "results": "Results", "demo": "Demo scenario", "cautious": "Cautious", "bold": "Bold", "score": "Score", "good": "Comfortable margin", "mid": "Workable, watch the margins", "bad": "Risky: change the plan", "notes": "Field notes", "footer": "Local and private: runs only on 127.0.0.1, no cloud, no telemetry.", "api": "JSON API: GET /api/health · GET /api/demo · POST /api/survey", "live": "Live calculation in your browser; the same core runs in the CLI.", "slogan": "Overlap today, no holes in the map tomorrow.", "about": "Plans aerial survey grids: photo footprint, ground resolution, line spacing, photo count and flight time from altitude, camera field of view and overlaps.", "note1": "Ground resolution assumes a 5472 px wide image; check your camera before trusting centimeters.", "note2": "Front overlap below 60% usually breaks photogrammetry stitching.", "disc": "Planning estimate only; follow local drone regulation, altitude limits and airspace rules.", "f_altitude_m": "Altitude", "f_fov_deg": "Camera field of view", "f_overlap_pct": "Front overlap", "f_side_overlap_pct": "Side overlap", "f_speed_ms": "Flight speed", "f_area_ha": "Area to map", "m_footprint_m": "Photo footprint width", "m_gsd_cm": "Ground resolution (GSD)", "m_line_spacing_m": "Flight line spacing", "m_photos": "Photos needed", "m_flight_min": "Flight time", "m_score": "Survey score"}, "pt": {"inputs": "Entradas do cenário", "results": "Resultados", "demo": "Cenário demo", "cautious": "Cauteloso", "bold": "Ousado", "score": "Nota", "good": "Margem confortável", "mid": "Viável, vigie as margens", "bad": "Arriscado: mude o plano", "notes": "Notas de campo", "footer": "Local e privado: roda só em 127.0.0.1, sem nuvem, sem telemetria.", "api": "API JSON: GET /api/health · GET /api/demo · POST /api/survey", "live": "Cálculo ao vivo no navegador; o mesmo núcleo roda na CLI.", "slogan": "Sobreposição hoje, nenhum buraco no mapa amanhã.", "about": "Planeja grades de levantamento aéreo: pegada da foto, resolução no solo, espaçamento das linhas, número de fotos e tempo de voo a partir de altitude, campo de visão e sobreposições.", "note1": "A resolução no solo assume imagem de 5472 px de largura; confira sua câmera antes de confiar nos centímetros.", "note2": "Sobreposição frontal abaixo de 60% costuma quebrar a costura da fotogrametria.", "disc": "Estimativa de planejamento; siga a regulamentação local de drones, limites de altitude e regras do espaço aéreo.", "f_altitude_m": "Altitude", "f_fov_deg": "Campo de visão da câmera", "f_overlap_pct": "Sobreposição frontal", "f_side_overlap_pct": "Sobreposição lateral", "f_speed_ms": "Velocidade de voo", "f_area_ha": "Área a mapear", "m_footprint_m": "Largura da pegada da foto", "m_gsd_cm": "Resolução no solo (GSD)", "m_line_spacing_m": "Espaçamento das linhas", "m_photos": "Fotos necessárias", "m_flight_min": "Tempo de voo", "m_score": "Nota do levantamento"}, "es": {"inputs": "Entradas del escenario", "results": "Resultados", "demo": "Escenario demo", "cautious": "Cauteloso", "bold": "Audaz", "score": "Nota", "good": "Margen cómodo", "mid": "Viable, vigila los márgenes", "bad": "Arriesgado: cambia el plan", "notes": "Notas de campo", "footer": "Local y privado: funciona solo en 127.0.0.1, sin nube, sin telemetría.", "api": "API JSON: GET /api/health · GET /api/demo · POST /api/survey", "live": "Cálculo en vivo en el navegador; el mismo núcleo funciona en la CLI.", "slogan": "Solape hoy, ningún hueco en el mapa mañana.", "about": "Planifica cuadrículas de levantamiento aéreo: huella de la foto, resolución en el suelo, separación de líneas, número de fotos y tiempo de vuelo desde altitud, campo de visión y solapes.", "note1": "La resolución en el suelo asume una imagen de 5472 px de ancho; revisa tu cámara antes de confiar en los centímetros.", "note2": "Un solape frontal bajo el 60% suele romper la costura de la fotogrametría.", "disc": "Estimación de planificación; sigue la regulación local de drones, límites de altitud y reglas del espacio aéreo.", "f_altitude_m": "Altitud", "f_fov_deg": "Campo de visión", "f_overlap_pct": "Solape frontal", "f_side_overlap_pct": "Solape lateral", "f_speed_ms": "Velocidad de vuelo", "f_area_ha": "Área a mapear", "m_footprint_m": "Ancho de huella", "m_gsd_cm": "Resolución en suelo (GSD)", "m_line_spacing_m": "Separación de líneas", "m_photos": "Fotos necesarias", "m_flight_min": "Tiempo de vuelo", "m_score": "Nota del levantamiento"}};var FIELDS=[{"key": "altitude_m", "en": "Altitude", "pt": "Altitude", "es": "Altitud", "d": 80, "lo": 20, "hi": 200, "step": 5, "unit": "m"}, {"key": "fov_deg", "en": "Camera field of view", "pt": "Campo de vis\u00e3o da c\u00e2mera", "es": "Campo de visi\u00f3n", "d": 70, "lo": 40, "hi": 100, "step": 1, "unit": "\u00b0"}, {"key": "overlap_pct", "en": "Front overlap", "pt": "Sobreposi\u00e7\u00e3o frontal", "es": "Solape frontal", "d": 70, "lo": 40, "hi": 90, "step": 1, "unit": "%"}, {"key": "side_overlap_pct", "en": "Side overlap", "pt": "Sobreposi\u00e7\u00e3o lateral", "es": "Solape lateral", "d": 60, "lo": 30, "hi": 85, "step": 1, "unit": "%"}, {"key": "speed_ms", "en": "Flight speed", "pt": "Velocidade de voo", "es": "Velocidad de vuelo", "d": 8, "lo": 2, "hi": 20, "step": 0.5, "unit": "m/s"}, {"key": "area_ha", "en": "Area to map", "pt": "\u00c1rea a mapear", "es": "\u00c1rea a mapear", "d": 12, "lo": 0.5, "hi": 200, "step": 0.5, "unit": "ha"}];var METRICS=[{key:"footprint_m",unit:"m",dec:1,f:function(v){var altitude_m=v.altitude_m,fov_deg=v.fov_deg,overlap_pct=v.overlap_pct,side_overlap_pct=v.side_overlap_pct,speed_ms=v.speed_ms,area_ha=v.area_ha=v; return 2.0*altitude_m*tn(fov_deg*3.14159/360.0);}},{key:"gsd_cm",unit:"cm/px",dec:2,f:function(v){var altitude_m=v.altitude_m,fov_deg=v.fov_deg,overlap_pct=v.overlap_pct,side_overlap_pct=v.side_overlap_pct,speed_ms=v.speed_ms,area_ha=v.area_ha=v; return 2.0*altitude_m*tn(fov_deg*3.14159/360.0)*100.0/5472.0;}},{key:"line_spacing_m",unit:"m",dec:1,f:function(v){var altitude_m=v.altitude_m,fov_deg=v.fov_deg,overlap_pct=v.overlap_pct,side_overlap_pct=v.side_overlap_pct,speed_ms=v.speed_ms,area_ha=v.area_ha=v; return 2.0*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-side_overlap_pct/100.0);}},{key:"photos",unit:"",dec:0,f:function(v){var altitude_m=v.altitude_m,fov_deg=v.fov_deg,overlap_pct=v.overlap_pct,side_overlap_pct=v.side_overlap_pct,speed_ms=v.speed_ms,area_ha=v.area_ha=v; return area_ha*10000.0/(2.0*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-side_overlap_pct/100.0)*1.5*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-overlap_pct/100.0));}},{key:"flight_min",unit:"min",dec:1,f:function(v){var altitude_m=v.altitude_m,fov_deg=v.fov_deg,overlap_pct=v.overlap_pct,side_overlap_pct=v.side_overlap_pct,speed_ms=v.speed_ms,area_ha=v.area_ha=v; return area_ha*10000.0/(2.0*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-side_overlap_pct/100.0)*speed_ms)/60.0;}},{key:"score",unit:"/100",dec:1,f:function(v){var altitude_m=v.altitude_m,fov_deg=v.fov_deg,overlap_pct=v.overlap_pct,side_overlap_pct=v.side_overlap_pct,speed_ms=v.speed_ms,area_ha=v.area_ha=v; return cl(35.0+overlap_pct*0.45+side_overlap_pct*0.3-mx(0.0,altitude_m-120.0)*0.15,0.0,100.0);}}];
function mn(a,b){return Math.min(a,b)}function mx(a,b){return Math.max(a,b)}function sq(x){return Math.sqrt(x)}
function tn(x){return Math.tan(x)}function cl(x,a,b){return Math.max(a,Math.min(b,x))}function ab(x){return Math.abs(x)}
var lang=localStorage.getItem("ara2011-lang")||"en";if(!I18N[lang])lang="en";
var state={};FIELDS.forEach(function(f){state[f.key]=f.d});
var fieldsEl=document.getElementById("fields"),metricsEl=document.getElementById("metrics");
FIELDS.forEach(function(f){var d=document.createElement("div");d.innerHTML='<label><span data-f="'+f.key+'"></span> <b id="val-'+f.key+'"></b></label><input type="range" id="in-'+f.key+'" min="'+f.lo+'" max="'+f.hi+'" step="'+f.step+'" value="'+f.d+'">';
fieldsEl.appendChild(d);d.querySelector("input").addEventListener("input",function(e){state[f.key]=parseFloat(e.target.value);render()})});
function render(){var t=I18N[lang];document.documentElement.lang=lang==="pt"?"pt-BR":lang;
document.querySelectorAll("[data-i]").forEach(function(el){el.textContent=t[el.getAttribute("data-i")]});
document.querySelectorAll("[data-f]").forEach(function(el){el.textContent=t["f_"+el.getAttribute("data-f")]});
document.querySelectorAll(".langs button").forEach(function(b){b.className=b.getAttribute("data-lang")===lang?"on":""});
FIELDS.forEach(function(f){document.getElementById("val-"+f.key).textContent=state[f.key]+" "+f.unit;document.getElementById("in-"+f.key).value=state[f.key]});
var score=0;metricsEl.innerHTML=METRICS.map(function(m){var v=m.f(state);if(m.key==="score")score=v;
return '<div class="metric"><div class="v">'+v.toFixed(m.dec)+'</div><div class="k">'+t["m_"+m.key]+(m.unit?" ("+m.unit+")":"")+"</div></div>"}).join("");
document.getElementById("verdict").textContent=t.score+": "+score.toFixed(1)+"/100 — "+(score>=65?t.good:score>=40?t.mid:t.bad);}
document.querySelectorAll(".langs button").forEach(function(b){b.addEventListener("click",function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara2011-lang",lang);render()})});
function preset(k){FIELDS.forEach(function(f){state[f.key]=Math.max(f.lo,Math.min(f.hi,Math.round(f.d*k/f.step)*f.step))});render()}
document.getElementById("b-demo").addEventListener("click",function(){preset(1)});
document.getElementById("b-cautious").addEventListener("click",function(){preset(0.7)});
document.getElementById("b-bold").addEventListener("click",function(){preset(1.3)});
render();
</script></body></html>
"##;

/// Pure request handler, returns (status, content-type, body).
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE_HTML.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENT, PORT)),
        ("GET", "/api/demo") => (200, "application/json", result_json(&[])),
        ("POST", "/api/survey") => match parse_numbers(body) {
            Some(input) => (200, "application/json", result_json(&input)),
            None => (400, "application/json", "{\"error\":\"invalid JSON\"}".to_string()),
        },
        _ => (404, "text/plain", "not found".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 2011 Drone Survey Planner at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 8192];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (status, ctype, payload) = handle(method, path, body);
        let reason = if status == 200 { "OK" } else if status == 400 { "Bad Request" } else { "Not Found" };
        let _ = write!(stream, "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status, reason, ctype, payload.len(), payload);
    }
    Ok(())
}
