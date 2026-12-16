//! Servidor local (TcpListener, só stdlib) + página vinho/rosé de vidro.

use crate::grafico::grafico_demo;
use crate::json::texto;
use crate::nucleo::{analisar_json, demo, relatorio_json, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 270 · Mulheres em Rede</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#fff1f2;
background:radial-gradient(900px 520px at 90% -10%,#881337 0,transparent 60%),
radial-gradient(720px 460px at -10% 115%,#500f2e 0,transparent 55%),#2a0a18;min-height:100vh}
header{display:flex;align-items:center;gap:14px;padding:22px 32px;flex-wrap:wrap}
.logo{width:52px;height:52px;border-radius:50%;background:linear-gradient(135deg,#e11d63,#f9a8d4);
display:grid;place-items:center;font-weight:900;color:#2a0a18;font-size:18px}
h1{margin:0;font-size:28px}h1 span{color:#f9a8d4}.sub{color:#f3b8cd;margin:2px 0 0}
.pills{margin-left:auto;display:flex;gap:8px;flex-wrap:wrap}
.pill{border:1px solid #be4a76;background:rgba(225,29,99,.14);color:#ffe4ec;
padding:8px 16px;border-radius:999px;cursor:pointer;font-size:14px}
.pill.on{background:#f9a8d4;color:#2a0a18;font-weight:700}
main{padding:6px 32px 40px;max-width:1180px;margin:auto}
.vidro{background:rgba(255,255,255,.055);border:1px solid rgba(249,168,212,.28);
border-radius:26px;padding:24px;backdrop-filter:blur(8px)}
.heroi{display:grid;grid-template-columns:.9fr 1.1fr;gap:18px;margin:14px 0 22px}
@media(max-width:760px){.heroi{grid-template-columns:1fr}}
.numero{font-size:78px;font-weight:900;line-height:1;color:#f9a8d4}
.rotulo{color:#f3b8cd;text-transform:uppercase;letter-spacing:.12em;font-size:12px}
.pilar{margin:14px 0}.pilar .linha{display:flex;justify-content:space-between}
.barra{height:12px;background:#4a1228;border-radius:99px;overflow:hidden;margin-top:6px}
.barra i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,#e11d63,#f9a8d4)}
h2{margin:28px 0 12px;font-size:20px}
.circulos{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:16px}
.circulo{text-align:center;border-radius:26px;padding:22px;background:rgba(255,255,255,.05);
border:1px solid rgba(255,255,255,.13)}
.anel{width:104px;height:104px;margin:0 auto 12px;border-radius:50%;display:grid;place-items:center;
font-size:26px;font-weight:900;background:conic-gradient(#f472b6 var(--p),#4a1228 0)}
.anel span{background:#38091f;width:78px;height:78px;border-radius:50%;display:grid;place-items:center}
.meta{display:flex;gap:16px;align-items:center;padding:14px 0;border-bottom:1px solid rgba(255,255,255,.1)}
.meta .barra{flex:1;margin:0}.prazo{font-size:12px;font-weight:700;background:#500f2e;
color:#fbcfe8;padding:3px 10px;border-radius:99px;white-space:nowrap}
.item{display:flex;gap:12px;padding:10px 0;border-bottom:1px solid rgba(255,255,255,.08)}
.caixa{width:22px;height:22px;border-radius:7px;border:2px solid #f472b6;flex:none;
display:grid;place-items:center;color:#2a0a18;font-weight:900}
.caixa.feito{background:#f9a8d4}
.alerta{background:rgba(251,191,36,.1);border:1px solid rgba(251,191,36,.4);
border-radius:16px;padding:12px 16px;margin:8px 0}
.ressalva{background:rgba(225,29,99,.13);border:1px solid rgba(249,168,212,.45);
border-radius:18px;padding:16px 20px;margin-top:26px;line-height:1.55}
footer{color:#c97b9b;font-size:13px;padding:0 32px 28px;max-width:1180px;margin:auto}
</style></head><body>
<header><div class="logo">270</div>
<div><h1>Mulheres em <span>Rede</span></h1>
<p class="sub">apoio, carreira e segurança entre mulheres · local e privado</p></div>
<nav class="pills" id="pills"></nav></header>
<main>
<section class="heroi">
<div class="vidro"><div class="rotulo">índice da rede</div>
<div class="numero" id="indice">–</div>
<p class="sub">apoio 40% · carreira 35% · segurança 25%</p></div>
<div class="vidro" id="pilares"></div></section>
<h2>Círculos de apoio</h2><section class="circulos" id="circulos"></section>
<h2>Metas de carreira</h2><section class="vidro" id="metas"></section>
<h2>Checklist de segurança</h2><section class="vidro" id="seguranca"></section>
<h2>Alertas</h2><section id="alertas"></section>
<div class="ressalva" id="ressalva"></div>
</main>
<footer>ARA 270 roda só em 127.0.0.1:2700 — nada sai desta máquina.</footer>
<script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
fetch("/api/demo").then(r=>r.json()).then(d=>{
  document.getElementById("indice").textContent=d.indice_rede.toFixed(1);
  const pilares=[["Apoio",d.apoio_pct],["Carreira",d.carreira_pct],["Segurança",d.seguranca_pct]];
  document.getElementById("pilares").innerHTML=pilares.map(([n,v])=>`
    <div class="pilar"><div class="linha"><span>${n}</span><b>${v.toFixed(1)}%</b></div>
    <div class="barra"><i style="width:${v}%"></i></div></div>`).join("")
    +`<p class="sub">${d.circulos.length} círculos · ${d.total_participantes} mulheres na rede</p>`;
  document.getElementById("pills").innerHTML=
    ["apoio","carreira","segurança"].map((p,i)=>`<span class="pill ${i===0?"on":""}">${p}</span>`).join("");
  document.getElementById("circulos").innerHTML=d.circulos.map(c=>`
    <article class="circulo"><div class="anel" style="--p:${c.presenca_pct}%"><span>${c.presenca_pct.toFixed(0)}%</span></div>
    <b>${esc(c.nome)}</b><p class="sub">${esc(c.tema)} · ${c.participantes} mulheres<br>${c.encontros_mes} encontros/mês</p></article>`).join("");
  document.getElementById("metas").innerHTML=d.metas_carreira.map(m=>`
    <div class="meta"><div style="min-width:230px"><b>${esc(m.titulo)}</b>
    <div class="sub">${esc(m.area)} · próximo: ${esc(m.proximo_passo)}</div></div>
    <div class="barra"><i style="width:${m.progresso_pct}%"></i></div>
    <b>${m.progresso_pct.toFixed(0)}%</b><span class="prazo">${m.prazo_dias} dias</span></div>`).join("");
  document.getElementById("seguranca").innerHTML=d.seguranca.map(s=>`
    <div class="item"><div class="caixa ${s.feito?"feito":""}">${s.feito?"✓":""}</div>
    <div>${esc(s.item)} <span class="sub">(${esc(s.categoria)})</span></div></div>`).join("");
  document.getElementById("alertas").innerHTML=d.alertas.length
    ? d.alertas.map(a=>`<div class="alerta">! ${esc(a)}</div>`).join("")
    : '<p class="sub">Nenhum alerta agora.</p>';
  document.getElementById("ressalva").textContent=d.ressalva;
});
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 { "200 OK" } else if codigo == 400 { "400 Bad Request" } else { "404 Not Found" };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

/// Trata uma requisição crua e devolve (código, tipo, corpo). Testável.
pub fn tratar(requisicao: &str) -> (u16, &'static str, String) {
    let mut partes = requisicao.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("");
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"agente\":\"ara270\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            relatorio_json(&demo()),
        ),
        ("GET", "/api/grafico") => (200, "image/svg+xml", grafico_demo()),
        ("POST", "/api/analisar") => match analisar_json(corpo) {
            Ok(r) => (200, "application/json; charset=utf-8", relatorio_json(&r)),
            Err(e) => (
                400,
                "application/json; charset=utf-8",
                format!("{{\"erro\":{}}}", texto(&e)),
            ),
        },
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".to_string(),
        ),
    }
}

pub fn servir() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("porta 2700 livre");
    println!("ARA 270 Mulheres em Rede em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    for stream in listener.incoming() {
        if let Ok(mut stream) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 65536];
                let n = stream.read(&mut buf).unwrap_or(0);
                let requisicao = String::from_utf8_lossy(&buf[..n]).into_owned();
                let (codigo, tipo, corpo) = tratar(&requisicao);
                responder(&mut stream, codigo, tipo, &corpo);
            });
        }
    }
}
