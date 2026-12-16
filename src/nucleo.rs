//! Núcleo do ARA 270 — Mulheres em Rede.
//!
//! Círculos de apoio, metas de carreira e checklist de segurança, 100%
//! local. Ressalva honesta: isto organiza a rede — não substitui rede de
//! apoio real, atendimento especializado nem serviços de emergência.

use crate::json::{parse, texto, Valor};

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 2700;
pub const DATA_REFERENCIA: &str = "2026-12-16";
pub const RESSALVA: &str = "Ressalva: o Mulheres em Rede só organiza informações na sua máquina. \
Ele não substitui sua rede de apoio, atendimento especializado (jurídico, psicológico ou de saúde) \
nem serviços de emergência. Em risco imediato, ligue 190; para orientação e denúncia de violência \
contra a mulher no Brasil, o Ligue 180 é gratuito e sigiloso.";

#[derive(Debug, Clone, PartialEq)]
pub struct Circulo {
    pub nome: String,
    pub tema: String,
    pub participantes: u32,
    pub encontros_mes: u32,
    pub presenca_pct: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    pub titulo: String,
    pub area: String,
    pub progresso_pct: f64,
    pub prazo_dias: u32,
    pub proximo_passo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemSeguranca {
    pub item: String,
    pub categoria: String,
    pub feito: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub circulos: Vec<Circulo>,
    pub metas: Vec<Meta>,
    pub seguranca: Vec<ItemSeguranca>,
    pub total_participantes: u32,
    pub apoio_pct: f64,
    pub carreira_pct: f64,
    pub seguranca_pct: f64,
    pub indice_rede: f64,
    pub alertas: Vec<String>,
}

/// Mascara segredos colados por engano em campos livres.
pub fn mascarar(s: &str) -> String {
    let mut saida = String::new();
    for palavra in s.split_whitespace() {
        let minuscula = palavra.to_lowercase();
        // Só mascara padrão chave=valor / chave:valor — "Senhas trocadas"
        // é texto comum, não segredo.
        let eh_segredo = (minuscula.contains('=') || minuscula.contains(':'))
            && ["token", "senha", "password", "secret", "api_key", "bearer"]
                .iter()
                .any(|k| minuscula.contains(k));
        if !saida.is_empty() {
            saida.push(' ');
        }
        if eh_segredo {
            let chave = palavra.split(['=', ':']).next().unwrap_or("segredo");
            saida.push_str(&format!("{chave} ••••"));
        } else {
            saida.push_str(palavra);
        }
    }
    saida
}

fn campo_texto(obj: &Valor, campo: &str) -> String {
    mascarar(obj.get(campo).and_then(|v| v.texto()).unwrap_or("").trim())
}

fn campo_numero(obj: &Valor, campo: &str) -> Result<f64, String> {
    match obj.get(campo) {
        None => Ok(0.0),
        Some(v) => {
            let n = v
                .numero()
                .ok_or_else(|| format!("campo '{campo}' precisa ser número"))?;
            if n < 0.0 {
                return Err(format!("campo '{campo}' não pode ser negativo"));
            }
            Ok(n)
        }
    }
}

fn lista<'a>(entrada: &'a Valor, campo: &str) -> Result<&'a Vec<Valor>, String> {
    entrada
        .get(campo)
        .and_then(|v| v.lista())
        .ok_or_else(|| format!("entrada precisa de '{campo}': lista"))
}

pub fn analisar(entrada: &Valor) -> Result<Relatorio, String> {
    let mut circulos = Vec::new();
    for c in lista(entrada, "circulos")? {
        let nome = campo_texto(c, "nome");
        if nome.is_empty() {
            return Err("círculo sem nome".to_string());
        }
        circulos.push(Circulo {
            nome,
            tema: {
                let t = campo_texto(c, "tema");
                if t.is_empty() { "apoio".into() } else { t }
            },
            participantes: campo_numero(c, "participantes")? as u32,
            encontros_mes: campo_numero(c, "encontros_mes")? as u32,
            presenca_pct: campo_numero(c, "presenca_pct")?.min(100.0),
        });
    }
    if circulos.is_empty() {
        return Err("informe ao menos um círculo de apoio".to_string());
    }
    let mut metas = Vec::new();
    for m in lista(entrada, "metas_carreira")? {
        let titulo = campo_texto(m, "titulo");
        if titulo.is_empty() {
            return Err("meta de carreira sem título".to_string());
        }
        metas.push(Meta {
            titulo,
            area: {
                let a = campo_texto(m, "area");
                if a.is_empty() { "carreira".into() } else { a }
            },
            progresso_pct: campo_numero(m, "progresso_pct")?.min(100.0),
            prazo_dias: campo_numero(m, "prazo_dias")? as u32,
            proximo_passo: campo_texto(m, "proximo_passo"),
        });
    }
    let mut seguranca = Vec::new();
    for s in lista(entrada, "seguranca")? {
        let item = campo_texto(s, "item");
        if item.is_empty() {
            return Err("item de segurança sem descrição".to_string());
        }
        seguranca.push(ItemSeguranca {
            item,
            categoria: {
                let c = campo_texto(s, "categoria");
                if c.is_empty() { "geral".into() } else { c }
            },
            feito: s.get("feito").and_then(|v| v.bool()).unwrap_or(false),
        });
    }

    circulos.sort_by(|a, b| {
        b.presenca_pct
            .partial_cmp(&a.presenca_pct)
            .unwrap()
            .then(a.nome.cmp(&b.nome))
    });
    metas.sort_by(|a, b| a.prazo_dias.cmp(&b.prazo_dias).then(a.titulo.cmp(&b.titulo)));

    let total_participantes: u32 = circulos.iter().map(|c| c.participantes).sum();
    let apoio_pct = if total_participantes > 0 {
        circulos
            .iter()
            .map(|c| c.presenca_pct * c.participantes as f64)
            .sum::<f64>()
            / total_participantes as f64
    } else {
        0.0
    };
    let carreira_pct = if metas.is_empty() {
        0.0
    } else {
        metas.iter().map(|m| m.progresso_pct).sum::<f64>() / metas.len() as f64
    };
    let seguranca_pct = if seguranca.is_empty() {
        0.0
    } else {
        100.0 * seguranca.iter().filter(|s| s.feito).count() as f64 / seguranca.len() as f64
    };
    let indice_rede = 0.40 * apoio_pct + 0.35 * carreira_pct + 0.25 * seguranca_pct;

    let mut alertas = Vec::new();
    for c in &circulos {
        if c.presenca_pct < 60.0 {
            alertas.push(format!(
                "círculo {} com presença de {:.0}% — vale uma escuta sobre o que está pesando",
                c.nome, c.presenca_pct
            ));
        }
    }
    for m in &metas {
        if m.prazo_dias <= 30 && m.progresso_pct < 50.0 {
            alertas.push(format!(
                "meta \"{}\" vence em {} dias com {:.0}% — próximo passo: {}",
                m.titulo,
                m.prazo_dias,
                m.progresso_pct,
                if m.proximo_passo.is_empty() { "definir" } else { &m.proximo_passo }
            ));
        }
    }
    for s in seguranca.iter().filter(|s| !s.feito) {
        alertas.push(format!("segurança pendente ({}): {}", s.categoria, s.item));
    }

    Ok(Relatorio {
        circulos,
        metas,
        seguranca,
        total_participantes,
        apoio_pct: arredondar(apoio_pct),
        carreira_pct: arredondar(carreira_pct),
        seguranca_pct: arredondar(seguranca_pct),
        indice_rede: arredondar(indice_rede),
        alertas,
    })
}

fn arredondar(n: f64) -> f64 {
    (n * 10.0).round() / 10.0
}

pub fn analisar_json(entrada: &str) -> Result<Relatorio, String> {
    analisar(&parse(entrada)?)
}

pub fn dados_demo_json() -> &'static str {
    r#"{
  "circulos": [
    {"nome": "Círculo Aurora", "tema": "apoio mútuo", "participantes": 14, "encontros_mes": 4, "presenca_pct": 86},
    {"nome": "Mães que Estudam", "tema": "estudo e filhos", "participantes": 11, "encontros_mes": 2, "presenca_pct": 73},
    {"nome": "Empreendedoras do Bairro", "tema": "negócios", "participantes": 19, "encontros_mes": 2, "presenca_pct": 64},
    {"nome": "Leitura e Escrita", "tema": "cultura", "participantes": 8, "encontros_mes": 4, "presenca_pct": 52}
  ],
  "metas_carreira": [
    {"titulo": "Terminar o curso técnico", "area": "formação", "progresso_pct": 72, "prazo_dias": 90, "proximo_passo": "entregar o projeto final"},
    {"titulo": "Montar portfólio", "area": "trabalho", "progresso_pct": 35, "prazo_dias": 21, "proximo_passo": "fotografar os três melhores trabalhos"},
    {"titulo": "Reserva de emergência", "area": "finanças", "progresso_pct": 48, "prazo_dias": 180, "proximo_passo": "guardar o próximo extra"},
    {"titulo": "Inglês para entrevistas", "area": "formação", "progresso_pct": 60, "prazo_dias": 60, "proximo_passo": "simulado com uma parceira"}
  ],
  "seguranca": [
    {"item": "Contato de emergência salvo e compartilhado com uma pessoa de confiança", "categoria": "rede", "feito": true},
    {"item": "Cópias de documentos importantes guardadas fora de casa", "categoria": "documentos", "feito": true},
    {"item": "Senhas trocadas e autenticação em duas etapas ativada", "categoria": "digital", "feito": false},
    {"item": "Localização compartilhada só com quem eu escolhi", "categoria": "digital", "feito": true},
    {"item": "Plano de saída combinado com uma vizinha", "categoria": "rede", "feito": false},
    {"item": "Dinheiro de emergência acessível", "categoria": "finanças", "feito": true}
  ]
}"#
}

pub fn demo() -> Relatorio {
    analisar_json(dados_demo_json()).expect("demo válida")
}

pub fn texto_relatorio(r: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str("ARA 270 · Mulheres em Rede — apoio, carreira e segurança entre mulheres\n");
    s.push_str(&format!(
        "Referência: {DATA_REFERENCIA} (demo offline, dados fictícios)\n"
    ));
    s.push_str(&format!(
        "Índice da rede: {:.1}/100 · apoio {:.1}% · carreira {:.1}% · segurança {:.1}%\n",
        r.indice_rede, r.apoio_pct, r.carreira_pct, r.seguranca_pct
    ));
    s.push_str(&format!(
        "Círculos: {} · participantes: {}\n\nCírculos de apoio:\n",
        r.circulos.len(),
        r.total_participantes
    ));
    for c in &r.circulos {
        s.push_str(&format!(
            "  {} [{}] — {} mulheres, {} encontros/mês, presença {:.0}%\n",
            c.nome, c.tema, c.participantes, c.encontros_mes, c.presenca_pct
        ));
    }
    s.push_str("\nMetas de carreira (por prazo):\n");
    for m in &r.metas {
        s.push_str(&format!(
            "  {:.0}%  {} [{}] — prazo {} dias; próximo passo: {}\n",
            m.progresso_pct, m.titulo, m.area, m.prazo_dias, m.proximo_passo
        ));
    }
    s.push_str("\nSegurança:\n");
    for item in &r.seguranca {
        s.push_str(&format!(
            "  [{}] ({}) {}\n",
            if item.feito { "x" } else { " " },
            item.categoria,
            item.item
        ));
    }
    if !r.alertas.is_empty() {
        s.push_str("\nAlertas:\n");
        for a in &r.alertas {
            s.push_str(&format!("  ! {a}\n"));
        }
    }
    s.push_str(&format!("\n{RESSALVA}\n"));
    s
}

pub fn relatorio_json(r: &Relatorio) -> String {
    let circulos: Vec<String> = r
        .circulos
        .iter()
        .map(|c| {
            format!(
                "{{\"nome\":{},\"tema\":{},\"participantes\":{},\"encontros_mes\":{},\"presenca_pct\":{:.1}}}",
                texto(&c.nome), texto(&c.tema), c.participantes, c.encontros_mes, c.presenca_pct
            )
        })
        .collect();
    let metas: Vec<String> = r
        .metas
        .iter()
        .map(|m| {
            format!(
                "{{\"titulo\":{},\"area\":{},\"progresso_pct\":{:.1},\"prazo_dias\":{},\"proximo_passo\":{}}}",
                texto(&m.titulo), texto(&m.area), m.progresso_pct, m.prazo_dias,
                texto(&m.proximo_passo)
            )
        })
        .collect();
    let seguranca: Vec<String> = r
        .seguranca
        .iter()
        .map(|i| {
            format!(
                "{{\"item\":{},\"categoria\":{},\"feito\":{}}}",
                texto(&i.item), texto(&i.categoria), i.feito
            )
        })
        .collect();
    let alertas: Vec<String> = r.alertas.iter().map(|a| texto(a)).collect();
    format!(
        "{{\"agente\":\"ara270\",\"data_referencia\":{},\"indice_rede\":{:.1},\"apoio_pct\":{:.1},\
\"carreira_pct\":{:.1},\"seguranca_pct\":{:.1},\"total_participantes\":{},\"circulos\":[{}],\
\"metas_carreira\":[{}],\"seguranca\":[{}],\"alertas\":[{}],\"ressalva\":{}}}",
        texto(DATA_REFERENCIA),
        r.indice_rede,
        r.apoio_pct,
        r.carreira_pct,
        r.seguranca_pct,
        r.total_participantes,
        circulos.join(","),
        metas.join(","),
        seguranca.join(","),
        alertas.join(","),
        texto(RESSALVA)
    )
}
