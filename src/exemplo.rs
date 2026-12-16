//! Demo embutida: o mesmo JSON de exemplo/snippets.json (include_str!),
//! com data de referência fixa 2026-12-16 — nada depende do relógio.

use crate::nucleo::{processar, Relatorio};

pub const ENTRADA_DEMO: &str = include_str!("../exemplo/snippets.json");

pub fn relatorio_demo() -> Relatorio {
    processar(ENTRADA_DEMO).expect("exemplo embutido é JSON válido")
}
