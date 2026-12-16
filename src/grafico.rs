//! Gráfico determinístico: a colcha da demo — um retalho costurado por
//! snippet, na ordem recomendada, com pontos e placeholders.

use crate::exemplo::relatorio_demo;

const TECIDOS: [&str; 6] = ["#e63946", "#f4a261", "#2a9d8f", "#4361ee", "#9b5de5", "#e9c46a"];

pub fn grafico_svg() -> String {
    let r = relatorio_demo();
    let mut partes = vec![
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"400\" viewBox=\"0 0 760 400\">".to_string(),
        "<rect width=\"760\" height=\"400\" fill=\"#f3e9d2\"/>".to_string(),
        "<text x=\"28\" y=\"40\" font-family=\"monospace\" font-size=\"20\" fill=\"#4a3520\">ARA 795 — colcha de snippets (demo)</text>".to_string(),
        format!(
            "<text x=\"28\" y=\"64\" font-family=\"monospace\" font-size=\"13\" fill=\"#8a7358\">{} em {} · {} retalhos na ordem recomendada</text>",
            r.contexto.linguagem, r.contexto.arquivo, r.total_snippets
        ),
    ];
    for (i, e) in r.expansoes.iter().enumerate() {
        let col = i % 3;
        let lin = i / 3;
        let x = 28 + col * 240;
        let y = 88 + lin * 140;
        let cor = TECIDOS[i % TECIDOS.len()];
        partes.push(format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"224\" height=\"124\" rx=\"8\" fill=\"{cor}\"/>"
        ));
        partes.push(format!(
            "<rect x=\"{}\" y=\"{}\" width=\"208\" height=\"108\" rx=\"6\" fill=\"none\" stroke=\"#fff8ec\" stroke-width=\"2.5\" stroke-dasharray=\"7 6\"/>",
            x + 8,
            y + 8
        ));
        partes.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#fff8ec\">{}</text>",
            x + 18,
            y + 38,
            e.nome
        ));
        partes.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"12.5\" fill=\"#fff8ec\">prefixo '{}' · {} pts</text>",
            x + 18,
            y + 62,
            e.prefixo,
            e.pontos
        ));
        partes.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"12.5\" fill=\"#fff8ec\">{} placeholder(s) · {} aviso(s)</text>",
            x + 18,
            y + 86,
            e.placeholders.len(),
            e.avisos.len()
        ));
    }
    partes.push(
        "<text x=\"28\" y=\"384\" font-family=\"monospace\" font-size=\"12\" fill=\"#8a7358\">costura tracejada = placeholders que se adaptam ao contexto</text>".to_string(),
    );
    partes.push("</svg>".to_string());
    partes.push(String::new());
    partes.join("\n")
}
