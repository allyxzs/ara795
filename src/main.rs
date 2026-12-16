//! CLI do ARA 795 · Snippets Inteligentes:
//! demo, expandir, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara795::exemplo::relatorio_demo;
use ara795::grafico::grafico_svg;
use ara795::nucleo::{processar, relatorio_json, relatorio_texto};
use ara795::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 795 · Snippets Inteligentes — cada trecho, um retalho da colcha
Biblioteca de snippets com placeholders, escolhas e variáveis de contexto,
expansão adaptada (indentação, nome do arquivo, seleção) e recomendação
por linguagem, prefixo digitado e tags. 100% local, sem crates externas.

Uso:
  ara795 demo                          expande a biblioteca de demonstração
  ara795 expandir <snippets.json>      expande e recomenda a partir do JSON
  ara795 expandir <arq> --json         relatório em JSON
  ara795 grafico [caminho]             gera o SVG da colcha (padrão: assets/grafico.svg)
  ara795 serve [porta]                 colcha interativa em http://127.0.0.1:7950/
  ara795 --version                     versão
  ara795 --help                        esta ajuda

Placeholders: $1, ${1:padrão}, ${1|a,b,c|}, $0 (parada final).
Variáveis: $TM_FILENAME, $TM_FILENAME_BASE, $TM_DIRECTORY,
$TM_SELECTED_TEXT, $NOME_CLASSE, $NOME_ARQUIVO_SNAKE, $LINGUAGEM, $DATA, $ANO.
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            print!("{}", relatorio_texto(&relatorio_demo()));
            ExitCode::SUCCESS
        }
        "expandir" => expandir_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("colcha escrita em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara795 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn expandir_cli(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    let Some(caminho) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("uso: ara795 expandir <snippets.json> [--json]");
        return ExitCode::FAILURE;
    };
    let conteudo = match std::fs::read_to_string(caminho) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match processar(&conteudo) {
        Ok(r) => {
            if json {
                print!("{}", relatorio_json(&r));
            } else {
                print!("{}", relatorio_texto(&r));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("JSON inválido em {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
