//! ARA 2011 Drone Survey Planner — core model. Plans aerial survey grids: photo footprint, ground resolution, line spacing, photo count and flight time from altitude, camera field of view and overlaps.
//! Ground resolution assumes a 5472 px wide image; check your camera before trusting centimeters.

pub const AGENT: &str = "ara2011";
pub const PORT: u16 = 20110;
pub const VERSION: &str = "1.0.0";

pub struct Field { pub key: &'static str, pub def: f64, pub lo: f64, pub hi: f64, pub unit: &'static str }
pub struct Metric { pub key: &'static str, pub label: &'static str, pub unit: &'static str, pub dec: usize, pub value: f64 }

pub const FIELDS: &[Field] = &[
    Field { key: "altitude_m", def: 80.0, lo: 20.0, hi: 200.0, unit: "m" },
    Field { key: "fov_deg", def: 70.0, lo: 40.0, hi: 100.0, unit: "°" },
    Field { key: "overlap_pct", def: 70.0, lo: 40.0, hi: 90.0, unit: "%" },
    Field { key: "side_overlap_pct", def: 60.0, lo: 30.0, hi: 85.0, unit: "%" },
    Field { key: "speed_ms", def: 8.0, lo: 2.0, hi: 20.0, unit: "m/s" },
    Field { key: "area_ha", def: 12.0, lo: 0.5, hi: 200.0, unit: "ha" },
];

pub fn mn(a: f64, b: f64) -> f64 { a.min(b) }
pub fn mx(a: f64, b: f64) -> f64 { a.max(b) }
pub fn sq(x: f64) -> f64 { x.sqrt() }
pub fn tn(x: f64) -> f64 { x.tan() }
pub fn cl(x: f64, a: f64, b: f64) -> f64 { x.max(a).min(b) }
pub fn ab(x: f64) -> f64 { x.abs() }

fn get(input: &[(String, f64)], key: &str) -> f64 {
    let f = FIELDS.iter().find(|f| f.key == key).unwrap();
    let v = input.iter().find(|(k, _)| k == key).map(|(_, v)| *v).unwrap_or(f.def);
    if v.is_finite() { cl(v, f.lo, f.hi) } else { f.def }
}

/// Normalized input pairs (defaults filled, values clamped).
pub fn normalize(input: &[(String, f64)]) -> Vec<(String, f64)> {
    FIELDS.iter().map(|f| (f.key.to_string(), get(input, f.key))).collect()
}

/// Evaluate the domain model. Front overlap below 60% usually breaks photogrammetry stitching.
pub fn compute(input: &[(String, f64)]) -> Vec<Metric> {
    let altitude_m = get(input, "altitude_m"); let _ = altitude_m;
    let fov_deg = get(input, "fov_deg"); let _ = fov_deg;
    let overlap_pct = get(input, "overlap_pct"); let _ = overlap_pct;
    let side_overlap_pct = get(input, "side_overlap_pct"); let _ = side_overlap_pct;
    let speed_ms = get(input, "speed_ms"); let _ = speed_ms;
    let area_ha = get(input, "area_ha"); let _ = area_ha;
    vec![
        Metric { key: "footprint_m", label: "Photo footprint width", unit: "m", dec: 1, value: 2.0*altitude_m*tn(fov_deg*3.14159/360.0) },
        Metric { key: "gsd_cm", label: "Ground resolution (GSD)", unit: "cm/px", dec: 2, value: 2.0*altitude_m*tn(fov_deg*3.14159/360.0)*100.0/5472.0 },
        Metric { key: "line_spacing_m", label: "Flight line spacing", unit: "m", dec: 1, value: 2.0*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-side_overlap_pct/100.0) },
        Metric { key: "photos", label: "Photos needed", unit: "", dec: 0, value: area_ha*10000.0/(2.0*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-side_overlap_pct/100.0)*1.5*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-overlap_pct/100.0)) },
        Metric { key: "flight_min", label: "Flight time", unit: "min", dec: 1, value: area_ha*10000.0/(2.0*altitude_m*tn(fov_deg*3.14159/360.0)*(1.0-side_overlap_pct/100.0)*speed_ms)/60.0 },
        Metric { key: "score", label: "Survey score", unit: "/100", dec: 1, value: cl(35.0+overlap_pct*0.45+side_overlap_pct*0.3-mx(0.0,altitude_m-120.0)*0.15,0.0,100.0) },
    ]
}

pub fn score_of(ms: &[Metric]) -> f64 {
    ms.iter().find(|m| m.key == "score").map(|m| m.value).unwrap_or(0.0)
}

pub fn verdict(score: f64) -> &'static str {
    if score >= 65.0 { "good" } else if score >= 40.0 { "mid" } else { "bad" }
}

pub fn result_json(input: &[(String, f64)]) -> String {
    let ms = compute(input);
    let norm = normalize(input);
    let inp: Vec<String> = norm.iter().map(|(k, v)| format!("\"{}\":{}", k, v)).collect();
    let mets: Vec<String> = ms.iter().map(|m| format!("\"{}\":{:.6}", m.key, m.value)).collect();
    format!("{{\"agente\":\"{}\",\"input\":{{{}}},\"metrics\":{{{}}},\"score\":{:.6},\"verdict\":\"{}\"}}",
        AGENT, inp.join(","), mets.join(","), score_of(&ms), verdict(score_of(&ms)))
}
