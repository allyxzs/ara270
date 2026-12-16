use ara270::grafico::grafico_demo;
use ara270::json::{parse, Valor};
use ara270::nucleo::{analisar_json, demo, mascarar, relatorio_json, texto_relatorio};
use ara270::web::tratar;

#[test]
fn demo_totais_e_indice() {
    let r = demo();
    assert_eq!(r.circulos.len(), 4);
    assert_eq!(r.total_participantes, 52);
    assert!(r.indice_rede > 0.0 && r.indice_rede < 100.0);
    assert!((r.seguranca_pct - 66.7).abs() < 0.05);
}

#[test]
fn demo_deterministica() {
    assert_eq!(demo(), demo());
    assert_eq!(texto_relatorio(&demo()), texto_relatorio(&demo()));
    assert_eq!(grafico_demo(), grafico_demo());
}

#[test]
fn ordenacoes() {
    let r = demo();
    assert_eq!(r.circulos[0].nome, "Círculo Aurora");
    assert_eq!(r.metas[0].titulo, "Montar portfólio");
}

#[test]
fn alertas_cobrem_os_tres_pilares() {
    let r = demo();
    let texto = r.alertas.join("\n");
    assert!(texto.contains("Leitura e Escrita"), "{texto}");
    assert!(texto.contains("Montar portfólio"), "{texto}");
    assert!(texto.contains("segurança pendente"), "{texto}");
}

#[test]
fn ressalva_presente_no_relatorio_e_json() {
    assert!(texto_relatorio(&demo()).contains("Ligue 180"));
    assert!(relatorio_json(&demo()).contains("não substitui"));
}

#[test]
fn entrada_invalida() {
    assert!(analisar_json("{}").is_err());
    assert!(analisar_json(
        r#"{"circulos":[],"metas_carreira":[],"seguranca":[]}"#
    )
    .is_err());
    assert!(analisar_json(
        r#"{"circulos":[{"nome":"X","presenca_pct":-5}],"metas_carreira":[],"seguranca":[]}"#
    )
    .is_err());
    assert!(analisar_json("não é json").is_err());
}

#[test]
fn segredo_mascarado() {
    let r = analisar_json(
        r#"{"circulos":[{"nome":"Círculo token=abc123","participantes":3,"presenca_pct":80}],
            "metas_carreira":[{"titulo":"Meta senha=minhasenha"}],
            "seguranca":[]}"#,
    )
    .unwrap();
    let texto = relatorio_json(&r);
    assert!(!texto.contains("abc123"));
    assert!(!texto.contains("minhasenha"));
    assert!(mascarar("oi token=xyz tchau").contains("••••"));
}

#[test]
fn json_parser_aninhado() {
    let v = parse(r#"{"a":[1,2.5,true,null,"çã"],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(parse("123").unwrap(), Valor::Numero(123.0));
    assert!(parse("{").is_err());
}

#[test]
fn grafico_contem_pilares() {
    let svg = grafico_demo();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("Índice da rede"));
}

#[test]
fn servidor_health_demo_pagina() {
    let (codigo, _, corpo) = tratar("GET /api/health HTTP/1.1\r\n\r\n");
    assert_eq!(codigo, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara270\",\"porta\":2700}");
    let (codigo, _, corpo) = tratar("GET /api/demo HTTP/1.1\r\n\r\n");
    assert_eq!(codigo, 200);
    assert!(corpo.contains("\"indice_rede\""));
    let (codigo, tipo, corpo) = tratar("GET / HTTP/1.1\r\n\r\n");
    assert_eq!(codigo, 200);
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("Mulheres em"));
}

#[test]
fn servidor_post_e_erros() {
    let corpo = r#"{"circulos":[{"nome":"Novo","participantes":5,"presenca_pct":90}],"metas_carreira":[],"seguranca":[]}"#;
    let req = format!("POST /api/analisar HTTP/1.1\r\nContent-Length: {}\r\n\r\n{}", corpo.len(), corpo);
    let (codigo, _, resposta) = tratar(&req);
    assert_eq!(codigo, 200);
    assert!(resposta.contains("Novo"));
    let (codigo, _, _) = tratar("POST /api/analisar HTTP/1.1\r\n\r\n{}");
    assert_eq!(codigo, 400);
    let (codigo, _, _) = tratar("GET /nada HTTP/1.1\r\n\r\n");
    assert_eq!(codigo, 404);
}
