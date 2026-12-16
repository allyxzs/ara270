use ara270::grafico::grafico_demo;
use ara270::nucleo::{analisar_json, demo, texto_relatorio, VERSAO};
use ara270::web::servir;
use std::process::ExitCode;

const USO: &str = "ARA 270 · Mulheres em Rede — apoio, carreira e segurança entre mulheres\n\n\
Uso:\n  ara270 demo                    relatório da demo offline (dados fictícios)\n  \
ara270 analisar <rede.json>    analisa círculos, metas e segurança (JSON local)\n  \
ara270 grafico [saida.svg]     gera o gráfico SVG dos pilares\n  \
ara270 serve                   página local em http://127.0.0.1:2700\n  \
ara270 --version               versão\n";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    match comando {
        "" | "-h" | "--help" | "ajuda" => {
            print!("{USO}");
            ExitCode::SUCCESS
        }
        "--version" => {
            println!("ara270 {VERSAO}");
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", texto_relatorio(&demo()));
            ExitCode::SUCCESS
        }
        "analisar" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara270 analisar <rede.json>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|s| analisar_json(&s))
            {
                Ok(r) => {
                    print!("{}", texto_relatorio(&r));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_demo()) {
                Ok(()) => {
                    println!("gráfico escrito em {destino}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            servir();
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{USO}");
            ExitCode::from(2)
        }
    }
}
