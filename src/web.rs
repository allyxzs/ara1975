//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19750;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Mushroom Foraging Safety Notebook · ara1975</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#34d39933,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#34d399}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#34d399;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#34d399;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#34d399;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#34d399;border:1.5px solid #34d399;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#34d39914;border:1px solid #34d39955;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px;text-align:left}
.danger{margin-top:16px;background:#3a1414;border:2px solid #f87171;border-radius:14px;padding:14px 16px;color:#fecaca;font-size:15px;font-weight:700;text-align:left}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:24px;color:#34d399;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:minmax(260px,5fr) minmax(300px,7fr);gap:22px}@media(max-width:760px){.wrap{grid-template-columns:1fr}}.hero{border-left:6px solid #34d399;text-align:left}.hero svg{width:100%;height:auto}body{background:radial-gradient(800px 600px at 0% 0%,#34d39926,transparent),radial-gradient(700px 500px at 100% 100%,#14532d55,transparent),#0a120e}
</style></head><body>
<header><div><h1><span class="num">ara1975</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 340 210" width="340" height="210" role="img" aria-label="forest mushroom log"><rect x="18" y="168" width="304" height="26" rx="13" fill="#2a1d12" stroke="#4a3520" stroke-width="3"/><circle cx="52" cy="181" r="9" fill="none" stroke="#6b4f2e" stroke-width="3"/><circle cx="292" cy="181" r="7" fill="none" stroke="#6b4f2e" stroke-width="3"/><path d="M70 168 v-34 a10 10 0 0 1 20 0 v34 z" fill="#e7e5e4"/><path d="M38 136 a42 42 0 0 1 84 0 z" fill="#34d399"/><circle cx="66" cy="112" r="6" fill="#0a120e" opacity="0.55"/><circle cx="94" cy="120" r="4" fill="#0a120e" opacity="0.55"/><path d="M168 168 v-52 a13 13 0 0 1 26 0 v52 z" fill="#e7e5e4"/><path d="M122 118 a59 59 0 0 1 118 0 z" fill="#059669"/><circle cx="158" cy="84" r="8" fill="#d1fae5" opacity="0.8"/><circle cx="200" cy="96" r="6" fill="#d1fae5" opacity="0.8"/><circle cx="182" cy="70" r="5" fill="#d1fae5" opacity="0.8"/><path d="M272 168 v-26 a8 8 0 0 1 16 0 v26 z" fill="#e7e5e4"/><path d="M248 144 a32 32 0 0 1 64 0 z" fill="#6ee7b7"/><g fill="#a7f3d0"><circle cx="120" cy="40" r="2.5"/><circle cx="150" cy="28" r="2"/><circle cx="235" cy="36" r="2.5"/><circle cx="262" cy="58" r="2"/><circle cx="96" cy="62" r="2"/><circle cx="300" cy="92" r="2"/></g><path d="M30 168 q6-26 18-34 M310 168 q-4-22-16-30" stroke="#34d399" stroke-width="4" fill="none" stroke-linecap="round"/></svg><p id="t-hero"></p><div class="danger" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Mushroom Foraging Safety Notebook", "subtitle": "Observation log and danger flags — never edibility advice", "hero": "The forest log: cap, gills, spore print, lookalikes", "note": "⚠ NEVER eat a wild mushroom based on this app. It cannot identify species or assess edibility. Identification requires a qualified local expert examining the actual specimen in person.", "run": "Score observation", "demo": "Load demo", "result": "Notebook entry", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_habitat": "Habitat", "f_cap": "Cap colour", "f_gills": "Gills / underside", "f_spore_print": "Spore print", "f_smell": "Smell", "f_lookalikes": "Toxic lookalikes checked?", "f_expert": "Local expert consulted?", "f_photos": "Photos taken", "opt_oak_woodland": "Oak woodland", "opt_pine_forest": "Pine forest", "opt_meadow": "Meadow", "opt_garden": "Garden", "opt_dead_wood": "Dead wood", "opt_brown": "Brown", "opt_white": "White", "opt_red": "Red", "opt_yellow": "Yellow", "opt_grey": "Grey", "opt_pink": "Pink", "opt_none_pores": "No gills (pores/teeth)", "opt_not_done": "Not done", "opt_black": "Black", "opt_none_recorded": "None recorded", "opt_mushroomy": "Mushroomy", "opt_almond": "Almond / anise", "opt_chemical": "Chemical / inky", "opt_foul": "Foul", "opt_not_checked": "Not checked", "opt_checked": "Checked", "opt_not_consulted": "Not consulted", "opt_consulted": "Consulted in person", "r_completeness_pct": "Record completeness (%)", "r_risk_level": "Risk level", "r_red_flags": "Red flags", "r_missing_checks": "Missing checks", "r_verdict": "Verdict", "r_edibility": "Edibility", "r_warnings": "Warnings", "v_high": "HIGH — danger signs present", "v_unverified": "Unverified — treat as unsafe", "v_never_eat_on_app_advice": "DO NOT EAT based on this app", "v_not_assessed": "Not assessed — ever", "w_never_eat": "Never eat a wild mushroom based on this app; a complete record is not proof of safety.", "w_expert_local": "Only a qualified local expert examining the real specimen in person can identify it.", "w_toxic_lookalikes": "Deadly species mimic edible ones; lookalike checks are essential and still not a guarantee.", "w_white_gills_spore": "White gills with a white spore print is a classic danger combination (destroying-angel type).", "w_red_cap": "A red cap can signal toxic species; never taste to test.", "w_bad_smell": "Chemical or foul smell is a danger sign; do not taste.", "w_missing_spore_print": "Missing - spore print (20 pts).", "w_missing_lookalikes": "Missing - toxic lookalike check (20 pts).", "w_missing_expert": "Missing - local expert review (10 pts).", "w_missing_smell": "Missing - smell note (10 pts).", "w_few_photos": "Take at least 3 photos - cap, underside, base and habitat."}, "pt": {"title": "Mushroom Foraging Safety Notebook", "subtitle": "Diário de observação e sinais de perigo — nunca conselho de comestibilidade", "hero": "O tronco da floresta: chapéu, lamelas, esporada, sósias", "note": "⚠ NUNCA coma um cogumelo silvestre com base neste app. Ele não identifica espécies nem avalia comestibilidade. A identificação exige um especialista local qualificado examinando o exemplar real pessoalmente.", "run": "Pontuar observação", "demo": "Carregar demo", "result": "Registro do diário", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_habitat": "Habitat", "f_cap": "Cor do chapéu", "f_gills": "Lamelas / parte de baixo", "f_spore_print": "Esporada", "f_smell": "Cheiro", "f_lookalikes": "Sósias tóxicos checados?", "f_expert": "Especialista local consultado?", "f_photos": "Fotos tiradas", "opt_oak_woodland": "Mata de carvalhos", "opt_pine_forest": "Floresta de pinheiros", "opt_meadow": "Campo", "opt_garden": "Jardim", "opt_dead_wood": "Madeira morta", "opt_brown": "Marrom", "opt_white": "Branco", "opt_red": "Vermelho", "opt_yellow": "Amarelo", "opt_grey": "Cinza", "opt_pink": "Rosa", "opt_none_pores": "Sem lamelas (poros/dentes)", "opt_not_done": "Não feita", "opt_black": "Preta", "opt_none_recorded": "Nenhum registrado", "opt_mushroomy": "De cogumelo", "opt_almond": "Amêndoa / anis", "opt_chemical": "Químico / tinta", "opt_foul": "Fétido", "opt_not_checked": "Não checado", "opt_checked": "Checado", "opt_not_consulted": "Não consultado", "opt_consulted": "Consultado pessoalmente", "r_completeness_pct": "Completude do registro (%)", "r_risk_level": "Nível de risco", "r_red_flags": "Sinais de perigo", "r_missing_checks": "Checagens faltantes", "r_verdict": "Veredito", "r_edibility": "Comestibilidade", "r_warnings": "Alertas", "v_high": "ALTO — sinais de perigo presentes", "v_unverified": "Não verificado — trate como inseguro", "v_never_eat_on_app_advice": "NÃO COMA com base neste app", "v_not_assessed": "Não avaliada — nunca", "w_never_eat": "Nunca coma um cogumelo silvestre com base neste app; registro completo não é prova de segurança.", "w_expert_local": "Só um especialista local qualificado examinando o exemplar real pessoalmente pode identificá-lo.", "w_toxic_lookalikes": "Espécies mortais imitam comestíveis; checar sósias é essencial e ainda não é garantia.", "w_white_gills_spore": "Lamelas brancas com esporada branca é combinação clássica de perigo (tipo anjo-destruidor).", "w_red_cap": "Chapéu vermelho pode sinalizar espécie tóxica; nunca prove para testar.", "w_bad_smell": "Cheiro químico ou fétido é sinal de perigo; não prove.", "w_missing_spore_print": "Falta - esporada (20 pts).", "w_missing_lookalikes": "Falta - checagem de sósias tóxicos (20 pts).", "w_missing_expert": "Falta - revisão de especialista local (10 pts).", "w_missing_smell": "Falta - anotação de cheiro (10 pts).", "w_few_photos": "Tire pelo menos 3 fotos - chapéu, parte de baixo, base e habitat."}, "es": {"title": "Mushroom Foraging Safety Notebook", "subtitle": "Diario de observación y signos de peligro — nunca consejo de comestibilidad", "hero": "El tronco del bosque: sombrero, láminas, esporada, sosias", "note": "⚠ NUNCA comas un hongo silvestre basándote en esta app. No puede identificar especies ni evaluar la comestibilidad. La identificación requiere un experto local cualificado que examine el ejemplar real en persona.", "run": "Puntuar observación", "demo": "Cargar demo", "result": "Entrada del diario", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_habitat": "Hábitat", "f_cap": "Color del sombrero", "f_gills": "Láminas / parte inferior", "f_spore_print": "Esporada", "f_smell": "Olor", "f_lookalikes": "¿Sosias tóxicos revisados?", "f_expert": "¿Experto local consultado?", "f_photos": "Fotos tomadas", "opt_oak_woodland": "Bosque de robles", "opt_pine_forest": "Bosque de pinos", "opt_meadow": "Pradera", "opt_garden": "Jardín", "opt_dead_wood": "Madera muerta", "opt_brown": "Marrón", "opt_white": "Blanco", "opt_red": "Rojo", "opt_yellow": "Amarillo", "opt_grey": "Gris", "opt_pink": "Rosa", "opt_none_pores": "Sin láminas (poros/dientes)", "opt_not_done": "No hecha", "opt_black": "Negra", "opt_none_recorded": "Ninguno registrado", "opt_mushroomy": "A hongo", "opt_almond": "Almendra / anís", "opt_chemical": "Químico / tinta", "opt_foul": "Fétido", "opt_not_checked": "No revisado", "opt_checked": "Revisado", "opt_not_consulted": "No consultado", "opt_consulted": "Consultado en persona", "r_completeness_pct": "Completitud del registro (%)", "r_risk_level": "Nivel de riesgo", "r_red_flags": "Signos de peligro", "r_missing_checks": "Revisiones faltantes", "r_verdict": "Veredicto", "r_edibility": "Comestibilidad", "r_warnings": "Avisos", "v_high": "ALTO — signos de peligro presentes", "v_unverified": "No verificado — trátalo como inseguro", "v_never_eat_on_app_advice": "NO COMAS basándote en esta app", "v_not_assessed": "No evaluada — nunca", "w_never_eat": "Nunca comas un hongo silvestre basándote en esta app; un registro completo no es prueba de seguridad.", "w_expert_local": "Solo un experto local cualificado que examine el ejemplar real en persona puede identificarlo.", "w_toxic_lookalikes": "Las especies mortales imitan a las comestibles; revisar sosias es esencial y aun así no es garantía.", "w_white_gills_spore": "Láminas blancas con esporada blanca es una combinación clásica de peligro (tipo ángel destructor).", "w_red_cap": "Un sombrero rojo puede señalar una especie tóxica; nunca pruebes para comprobar.", "w_bad_smell": "El olor químico o fétido es un signo de peligro; no pruebes.", "w_missing_spore_print": "Falta - esporada (20 pts).", "w_missing_lookalikes": "Falta - revisión de sosias tóxicos (20 pts).", "w_missing_expert": "Falta - revisión de experto local (10 pts).", "w_missing_smell": "Falta - nota de olor (10 pts).", "w_few_photos": "Toma al menos 3 fotos - sombrero, parte inferior, base y hábitat."}};
var FIELDS=[{"id": "habitat", "type": "select", "options": ["oak_woodland", "pine_forest", "meadow", "garden", "dead_wood"], "default": "oak_woodland"}, {"id": "cap", "type": "select", "options": ["brown", "white", "red", "yellow", "grey"], "default": "brown"}, {"id": "gills", "type": "select", "options": ["white", "pink", "brown", "none_pores"], "default": "pink"}, {"id": "spore_print", "type": "select", "options": ["not_done", "white", "pink", "brown", "black"], "default": "brown"}, {"id": "smell", "type": "select", "options": ["none_recorded", "mushroomy", "almond", "chemical", "foul"], "default": "mushroomy"}, {"id": "lookalikes", "type": "select", "options": ["not_checked", "checked"], "default": "checked"}, {"id": "expert", "type": "select", "options": ["not_consulted", "consulted"], "default": "not_consulted"}, {"id": "photos", "type": "number", "options": null, "default": 6}];
var lang=localStorage.getItem("ara1975-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  if(typeof v==="string"&&t("v_"+v)!==("v_"+v))return t("v_"+v);
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  if(data.error){var e=document.createElement("div");e.className="warn";e.textContent=data.error;out.appendChild(e);return;}
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/log",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1975-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1975\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/log") => match parse_input(body).and_then(|i| plan(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1975 http://127.0.0.1:{}", actual);
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
