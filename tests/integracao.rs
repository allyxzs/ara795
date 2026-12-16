use std::collections::BTreeMap;

use ara795::exemplo::relatorio_demo;
use ara795::grafico::grafico_svg;
use ara795::nucleo::{expandir, nome_classe, processar, Contexto, Snippet};
use ara795::web::rotear;

fn contexto() -> Contexto {
    Contexto {
        linguagem: "typescript".into(),
        arquivo: "src/pedido-item.ts".into(),
        selecao: "total".into(),
        indentacao: "espacos-4".into(),
        prefixo_digitado: "cl".into(),
        tags: vec!["classe".into()],
        data: "2026-12-16".into(),
    }
}

fn snippet(corpo: &str) -> Snippet {
    Snippet {
        nome: "Teste".into(),
        prefixo: "teste".into(),
        linguagens: vec!["typescript".into()],
        descricao: String::new(),
        tags: vec![],
        corpo: corpo.into(),
    }
}

#[test]
fn demo_recomenda_classe_primeiro_e_expande() {
    let r = relatorio_demo();
    assert_eq!(r.total_snippets, 6);
    let primeiro = &r.expansoes[0];
    assert_eq!(primeiro.nome, "Classe com método");
    assert_eq!(primeiro.pontos, 90);
    assert!(primeiro.texto.contains("export class PedidoItem {"));
    assert!(primeiro.texto.contains("private campo = total;"));
    assert!(primeiro.texto.contains("calcularTotal(): number"));
    assert_eq!(primeiro.ordem_tab, vec![1, 2, 3, 4, 0]);
    // indentação de 2 espaços adaptada a partir dos tabs do corpo
    assert!(primeiro.texto.contains("\n  private"));
    assert!(primeiro.texto.contains("\n    return this.campo;"));
}

#[test]
fn demo_retalho_quebrado_acumula_avisos() {
    let r = relatorio_demo();
    let quebrado = r.expansoes.iter().find(|e| e.nome == "Retalho quebrado").unwrap();
    let avisos = quebrado.avisos.join(" ");
    assert!(avisos.contains("sem padrão nem valor"));
    assert!(avisos.contains("sem $0"));
    assert!(avisos.contains("variável desconhecida: $USUARIO_SECRETO"));
    assert!(avisos.contains("prefixo 'classe' repetido"));
}

#[test]
fn nome_classe_a_partir_do_arquivo() {
    assert_eq!(nome_classe("src/pedido-item.ts"), "PedidoItem");
    assert_eq!(nome_classe("meu_modulo.py"), "MeuModulo");
    assert_eq!(nome_classe("index.tsx"), "Index");
}

#[test]
fn espelho_escolha_e_escape() {
    let ctx = contexto();
    let mut valores = BTreeMap::new();
    valores.insert(2, "azul".to_string()); // fora das escolhas
    let e = expandir(
        &snippet("${1:nome} e $1, cor ${2|vermelho,verde|}, preço \\$5$0"),
        &ctx,
        &valores,
    );
    assert_eq!(e.texto, "nome e nome, cor vermelho, preço $5");
    assert!(e.avisos.iter().any(|a| a.contains("fora das escolhas")));
}

#[test]
fn variaveis_e_indentacao_tabs() {
    let mut ctx = contexto();
    ctx.indentacao = "tabs".into();
    let e = expandir(
        &snippet("// $TM_FILENAME em $TM_DIRECTORY ($ANO)\n\t$TM_SELECTED_TEXT$0"),
        &ctx,
        &BTreeMap::new(),
    );
    assert_eq!(e.texto, "// pedido-item.ts em src (2026)\n\ttotal");
}

#[test]
fn processar_json_e_erro() {
    let r = processar(r#"{"contexto":{"linguagem":"rust","arquivo":"src/main.rs"},
        "snippets":[{"nome":"Fn","prefixo":"fn","linguagens":["rust"],"corpo":"fn ${1:nome}() {$0}"}]}"#)
        .unwrap();
    assert_eq!(r.expansoes[0].pontos, 50);
    assert!(processar("{quebrado").is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("colcha de snippets"));
}

#[test]
fn rotas_health_demo_expandir_e_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"agente\":\"ara795\""));
    assert!(corpo.contains("\"porta\":7950"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("Classe com método"));

    let entrada = r#"{"contexto":{"linguagem":"python","arquivo":"app.py"},
        "snippets":[{"nome":"Def","prefixo":"def","linguagens":["python"],
        "corpo":"def ${1:nome}():\n\tpass$0"}]}"#;
    let (status, _, corpo) = rotear("POST", "/api/expandir", entrada);
    assert_eq!(status, 200);
    assert!(corpo.contains("def nome():"));

    let (status, _, _) = rotear("POST", "/api/expandir", "{quebrado");
    assert_eq!(status, 400);
    let (status, _, _) = rotear("GET", "/nada", "");
    assert_eq!(status, 404);

    let (status, _, pagina) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(pagina.contains("Snippets Inteligentes"));
    assert!(pagina.contains("retalho"));
}
