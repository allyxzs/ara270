//! Gráfico SVG determinístico: os três pilares da rede.

use crate::nucleo::{demo, Relatorio};

pub fn grafico_svg(r: &Relatorio) -> String {
    let pilares = [
        ("Apoio (círculos)", r.apoio_pct, "#f9a8d4"),
        ("Carreira (metas)", r.carreira_pct, "#e11d63"),
        ("Segurança (checklist)", r.seguranca_pct, "#fbbf24"),
        ("Índice da rede", r.indice_rede, "#fff1f2"),
    ];
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"330\" viewBox=\"0 0 880 330\">\n");
    s.push_str("<rect width=\"880\" height=\"330\" fill=\"#2a0a18\"/>\n");
    s.push_str("<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#fff1f2\">Mulheres em Rede — pilares da rede</text>\n");
    s.push_str("<text x=\"36\" y=\"76\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#f3b8cd\">apoio, carreira e segurança em % (demo offline)</text>\n");
    for (i, (nome, valor, cor)) in pilares.iter().enumerate() {
        let y = 108 + 52 * i;
        let w = (430.0 * valor / 100.0) as i64;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#ffe4ec\">{}</text>\n",
            y + 16, nome
        ));
        s.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"430\" height=\"20\" rx=\"10\" fill=\"#4a1228\"/>\n"
        ));
        s.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"{w}\" height=\"20\" rx=\"10\" fill=\"{cor}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"744\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"bold\" fill=\"#fda4af\">{:.1}%</text>\n",
            y + 16, valor
        ));
    }
    s.push_str("</svg>\n");
    s
}

pub fn grafico_demo() -> String {
    grafico_svg(&demo())
}
