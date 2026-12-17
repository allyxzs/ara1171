
use crate::json;
use crate::nucleo::{assess, cat_label, grade_label, msg, Place};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 11710;
pub fn page() -> &'static str { PAGE }
const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1171 — Physical Accessibility Guide</title>
<style>
*{box-sizing:border-box}:root{--accent:#7fb2e5;--accent2:#c7d7ea;--bg:#0b1220;--surface:rgba(255,255,255,.06);--text:#f4f6fb;--muted:#b8c0d4;--border:rgba(255,255,255,.14)}
body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 28%,transparent),transparent),var(--bg);color:var(--text)}
.wrap{max-width:1120px;margin:0 auto;padding:22px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:8px;align-items:center;padding:8px 14px;border:1px solid var(--border);border-radius:999px;background:var(--surface);backdrop-filter:blur(10px);font-weight:700}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button{padding:8px 16px;border-radius:999px;border:1px solid var(--border);background:var(--surface);color:var(--text);cursor:pointer;font-weight:700}
.langs button[aria-pressed='true']{background:linear-gradient(120deg,var(--accent),var(--accent2));color:#0b0f16;border-color:transparent}
.hero{display:grid;grid-template-columns:minmax(0,1.25fr) minmax(220px,.75fr);gap:26px;align-items:center;margin:30px 0 22px}
h1{font-size:clamp(30px,5vw,52px);line-height:1.05;margin:0 0 12px}.sub{color:var(--muted);font-size:17px;line-height:1.55;max-width:62ch}
.motif{position:relative;width:230px;height:230px;margin:auto}.motif i{position:absolute;border:2px solid var(--accent);border-radius:50%;opacity:.85}.motif i:nth-child(1){inset:0}.motif i:nth-child(2){inset:28px;border-color:var(--accent2)}.motif i:nth-child(3){inset:56px}.motif i:nth-child(4){inset:84px;background:radial-gradient(circle,var(--accent),transparent 70%)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr));gap:18px}
.card{background:var(--surface);border:1px solid var(--border);border-radius:22px;padding:20px;backdrop-filter:blur(12px);box-shadow:0 18px 40px rgba(0,0,0,.35)}
form{display:grid;gap:13px}label{display:grid;gap:6px;color:var(--muted);font-size:14px;font-weight:600}
input,select{width:100%;padding:11px 13px;border-radius:12px;border:1px solid var(--border);background:rgba(0,0,0,.28);color:var(--text);font-size:15px}
.check{display:flex;align-items:center;gap:10px}.check input{width:20px;height:20px;accent-color:var(--accent)}
.row{display:flex;flex-wrap:wrap;gap:10px;margin-top:16px}
.btn{padding:12px 20px;border-radius:999px;border:0;cursor:pointer;font-weight:800;font-size:15px;background:linear-gradient(120deg,var(--accent),var(--accent2));color:#0b0f16}
.btn.ghost{background:transparent;border:1px solid var(--border);color:var(--text)}
.big{font-size:clamp(52px,9vw,84px);font-weight:900;line-height:1;background:linear-gradient(120deg,var(--accent),#fff);-webkit-background-clip:text;background-clip:text;color:transparent}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,140px),1fr));gap:10px;margin:16px 0}
.metric{border:1px solid var(--border);border-radius:16px;padding:12px;background:rgba(0,0,0,.22)}.metric b{display:block;font-size:22px}.metric span{color:var(--muted);font-size:13px}
ul.lines{margin:8px 0 0;padding-left:20px;line-height:1.65;color:var(--muted)}ul.lines b{color:var(--text)}
.note{margin-top:18px;border-left:4px solid var(--accent);padding:12px 16px;background:var(--surface);border-radius:0 16px 16px 0;color:var(--muted);line-height:1.55}
footer{color:var(--muted);margin-top:22px;font-size:14px}
@media(max-width:720px){.hero{grid-template-columns:1fr}}
</style></head><body><div class="wrap">
<header><span class="pill">ARA 1171 · 127.0.0.1:11710</span>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div><div class='motif' aria-hidden='true'><i></i><i></i><i></i><i></i></div></section>
<div class="grid">
<section class="card"><form id="f"><label><span data-i18n='f_name'></span><input type='text' data-field='name' value='Community library'></label><label class='check'><input type='checkbox' data-field='step_free' checked> <span data-i18n='f_step_free'></span></label><label><span data-i18n='f_ramp_slope_pct'></span><input type='number' data-field='ramp_slope_pct' value='6'></label><label><span data-i18n='f_door_width_cm'></span><input type='number' data-field='door_width_cm' value='86'></label><label class='check'><input type='checkbox' data-field='accessible_toilet' checked> <span data-i18n='f_accessible_toilet'></span></label><label class='check'><input type='checkbox' data-field='tactile_paving' > <span data-i18n='f_tactile_paving'></span></label><label class='check'><input type='checkbox' data-field='handrails' checked> <span data-i18n='f_handrails'></span></label><label class='check'><input type='checkbox' data-field='elevator_or_ground' checked> <span data-i18n='f_elevator_or_ground'></span></label><label class='check'><input type='checkbox' data-field='reserved_parking' checked> <span data-i18n='f_reserved_parking'></span></label><label><span data-i18n='f_counter_height_cm'></span><input type='number' data-field='counter_height_cm' value='78'></label><label class='check'><input type='checkbox' data-field='clear_signage' checked> <span data-i18n='f_clear_signage'></span></label></form>
<div class="row"><button class="btn" id="run" data-i18n="run"></button><button class="btn ghost" id="demoBtn" data-i18n="demo"></button></div></section>
<section class="card"><h2 data-i18n="result"></h2><div class="big" id="big">—</div><p class="sub" id="headline" data-i18n="waiting"></p>
<div class="metrics" id="metrics"></div><ul class="lines" id="lines"></ul></section>
</div>
<div class="note"><b data-i18n="disclaimer"></b>: <span data-i18n="note"></span></div>
<footer data-i18n="privacy"></footer></div>
<script>
const I18N={"en": {"run": "Run analysis", "demo": "Load demo", "result": "Result", "waiting": "Fill in the form or load the demo to see the result here.", "disclaimer": "Honest note", "privacy": "Local and private: everything runs on 127.0.0.1 on your machine. Nothing is sent to the cloud.", "lang": "Language", "score": "Score", "title": "Physical Accessibility Guide", "subtitle": "Plain-language check of a place: entrance, doors, ramp, toilet, signage. Big score, clear barriers, no jargon.", "f_name": "Place name", "f_step_free": "Step-free entrance", "f_ramp_slope_pct": "Ramp slope (%) — 0 if none needed", "f_door_width_cm": "Narrowest door width (cm)", "f_accessible_toilet": "Accessible toilet", "f_tactile_paving": "Tactile paving", "f_handrails": "Handrails on ramps/stairs", "f_elevator_or_ground": "Everything on ground floor or lift", "f_reserved_parking": "Reserved parking near entrance", "f_counter_height_cm": "Counter height (cm)", "f_clear_signage": "Clear, large signage", "note": "This guide explains barriers in plain language. It does not replace an official accessibility audit, building-code inspection or the applicable technical standards."}, "pt": {"run": "Executar análise", "demo": "Carregar demo", "result": "Resultado", "waiting": "Preencha o formulário ou carregue a demo para ver o resultado aqui.", "disclaimer": "Ressalva honesta", "privacy": "Local e privado: tudo roda em 127.0.0.1 na sua máquina. Nada é enviado para a nuvem.", "lang": "Idioma", "score": "Pontuação", "title": "Guia de Acessibilidade Física", "subtitle": "Checagem de um lugar em linguagem simples: entrada, portas, rampa, banheiro, sinalização. Pontuação grande, barreiras claras, sem jargão.", "f_name": "Nome do lugar", "f_step_free": "Entrada sem degraus", "f_ramp_slope_pct": "Inclinação da rampa (%) — 0 se não precisar", "f_door_width_cm": "Largura da porta mais estreita (cm)", "f_accessible_toilet": "Banheiro acessível", "f_tactile_paving": "Piso tátil", "f_handrails": "Corrimãos em rampas/escadas", "f_elevator_or_ground": "Tudo no térreo ou com elevador", "f_reserved_parking": "Vaga reservada perto da entrada", "f_counter_height_cm": "Altura do balcão (cm)", "f_clear_signage": "Sinalização clara e grande", "note": "Este guia explica barreiras em linguagem simples. Não substitui auditoria oficial de acessibilidade, vistoria de obra nem as normas técnicas aplicáveis."}, "es": {"run": "Ejecutar análisis", "demo": "Cargar demo", "result": "Resultado", "waiting": "Completa el formulario o carga la demo para ver el resultado aquí.", "disclaimer": "Nota honesta", "privacy": "Local y privado: todo se ejecuta en 127.0.0.1 en tu máquina. Nada se envía a la nube.", "lang": "Idioma", "score": "Puntuación", "title": "Guía de Accesibilidad Física", "subtitle": "Revisión de un lugar en lenguaje sencillo: entrada, puertas, rampa, baño, señalización. Puntuación grande, barreras claras, sin jerga.", "f_name": "Nombre del lugar", "f_step_free": "Entrada sin escalones", "f_ramp_slope_pct": "Pendiente de la rampa (%) — 0 si no hace falta", "f_door_width_cm": "Ancho de la puerta más estrecha (cm)", "f_accessible_toilet": "Baño accesible", "f_tactile_paving": "Pavimento táctil", "f_handrails": "Pasamanos en rampas/escaleras", "f_elevator_or_ground": "Todo en planta baja o con ascensor", "f_reserved_parking": "Estacionamiento reservado cerca de la entrada", "f_counter_height_cm": "Altura del mostrador (cm)", "f_clear_signage": "Señalización clara y grande", "note": "Esta guía explica barreras en lenguaje sencillo. No sustituye una auditoría oficial de accesibilidad, una inspección de obra ni las normas técnicas aplicables."}};
let lang=localStorage.getItem('ara1171-lang')||'en'; if(!I18N[lang]) lang='en';
function apply(){document.documentElement.lang=(lang==='pt'?'pt-BR':lang);
 document.querySelectorAll('[data-i18n]').forEach(e=>{const v=I18N[lang][e.dataset.i18n]; if(v) e.textContent=v;});
 document.querySelectorAll('[data-lang]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.lang===lang?'true':'false'));
 document.title='ARA 1171 — '+I18N[lang].title;}
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem('ara1171-lang',lang);apply();});
function payload(){const o={};document.querySelectorAll('[data-field]').forEach(e=>{o[e.dataset.field]=e.type==='checkbox'?e.checked:(e.type==='number'?Number(e.value):e.value);});return o;}
function show(r){document.getElementById('big').textContent=(r.score??'—')+'/100';
 document.getElementById('headline').textContent=r.headline||'';
 document.getElementById('metrics').innerHTML=(r.metrics||[]).map(m=>'<div class="metric"><b>'+m.value+'</b><span>'+m.label+'</span></div>').join('');
 document.getElementById('lines').innerHTML=(r.lines||[]).map(l=>'<li>'+l+'</li>').join('');}
async function call(url,opt){const r=await fetch(url,opt);show(await r.json());}
document.getElementById('run').onclick=()=>call('/api/assess?lang='+lang,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(payload())});
document.getElementById('demoBtn').onclick=()=>call('/api/demo?lang='+lang);
apply();
</script></body></html>"##;
pub fn place_from(s: &str) -> Place {
    let d = Place::default();
    Place {
        name: json::get_str(s, "name").unwrap_or(d.name),
        step_free: json::get_bool(s, "step_free").unwrap_or(d.step_free),
        ramp_slope_pct: json::get_num(s, "ramp_slope_pct").unwrap_or(d.ramp_slope_pct),
        door_width_cm: json::get_num(s, "door_width_cm").unwrap_or(d.door_width_cm),
        accessible_toilet: json::get_bool(s, "accessible_toilet").unwrap_or(d.accessible_toilet),
        tactile_paving: json::get_bool(s, "tactile_paving").unwrap_or(d.tactile_paving),
        handrails: json::get_bool(s, "handrails").unwrap_or(d.handrails),
        elevator_or_ground: json::get_bool(s, "elevator_or_ground").unwrap_or(d.elevator_or_ground),
        reserved_parking: json::get_bool(s, "reserved_parking").unwrap_or(d.reserved_parking),
        counter_height_cm: json::get_num(s, "counter_height_cm").unwrap_or(d.counter_height_cm),
        clear_signage: json::get_bool(s, "clear_signage").unwrap_or(d.clear_signage),
    }
}
pub fn result_json(p: &Place, lang: &str) -> String {
    let r = assess(p);
    let metrics: Vec<String> = r.categories.iter()
        .map(|(c, v)| format!("{{\"label\":\"{}\",\"value\":\"{}%\"}}", cat_label(c, lang), v)).collect();
    let mut lines: Vec<String> = r.strengths.iter().map(|c| format!("\"✓ {}\"", json::esc(msg(c, lang)))).collect();
    lines.extend(r.barriers.iter().map(|c| format!("\"⚠ {}\"", json::esc(msg(c, lang)))));
    format!("{{\"score\":{},\"grade\":\"{}\",\"headline\":\"{} — {}\",\"metrics\":[{}],\"lines\":[{}]}}",
        r.score, r.grade, json::esc(&p.name), grade_label(r.grade, lang),
        metrics.join(","), lines.join(","))
}
fn lang_of(path: &str) -> &str {
    if path.contains("lang=pt") { "pt" } else if path.contains("lang=es") { "es" } else { "en" }
}
pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:11710");
    println!("ARA 1171 on http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("/").to_string();
            let lang = lang_of(&path);
            let (ctype, body) = if path.starts_with("/api/health") {
                ("application/json", format!("{{\"ok\":true,\"agente\":\"ara1171\",\"porta\":{}}}", PORT))
            } else if path.starts_with("/api/demo") {
                ("application/json", result_json(&Place::default(), lang))
            } else if method == "POST" && path.starts_with("/api/assess") {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                ("application/json", result_json(&place_from(body), lang))
            } else { ("text/html; charset=utf-8", page().to_string()) };
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                ctype, body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
