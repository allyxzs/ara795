//! Núcleo do ARA 795: biblioteca de snippets com placeholders, escolhas e
//! variáveis de contexto; expansão adaptada (indentação, nome do arquivo,
//! seleção) e recomendação por contexto. Determinístico e offline.

use std::collections::BTreeMap;

use crate::json::{analisar, escapar, Valor};

#[derive(Debug, Clone, Default)]
pub struct Contexto {
    pub linguagem: String,
    pub arquivo: String,
    pub selecao: String,
    pub indentacao: String,
    pub prefixo_digitado: String,
    pub tags: Vec<String>,
    pub data: String,
}

#[derive(Debug, Clone)]
pub struct Snippet {
    pub nome: String,
    pub prefixo: String,
    pub linguagens: Vec<String>,
    pub descricao: String,
    pub tags: Vec<String>,
    pub corpo: String,
}

#[derive(Debug, Clone)]
pub struct Placeholder {
    pub indice: u32,
    pub padrao: String,
    pub escolhas: Vec<String>,
    pub valor_usado: String,
}

#[derive(Debug, Clone)]
pub struct Expansao {
    pub nome: String,
    pub prefixo: String,
    pub pontos: i32,
    pub motivos: Vec<String>,
    pub placeholders: Vec<Placeholder>,
    pub ordem_tab: Vec<u32>,
    pub texto: String,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Relatorio {
    pub contexto: Contexto,
    pub expansoes: Vec<Expansao>,
    pub total_snippets: usize,
}

fn texto_de(v: &Valor, chave: &str) -> String {
    v.get(chave).and_then(|x| x.texto()).unwrap_or("").to_string()
}

pub fn ler_entrada(json: &str) -> Result<(Contexto, BTreeMap<u32, String>, Vec<Snippet>), String> {
    let raiz = analisar(json)?;
    let c = raiz.get("contexto").cloned().unwrap_or(Valor::Objeto(vec![]));
    let contexto = Contexto {
        linguagem: texto_de(&c, "linguagem"),
        arquivo: texto_de(&c, "arquivo"),
        selecao: texto_de(&c, "selecao"),
        indentacao: {
            let i = texto_de(&c, "indentacao");
            if i.is_empty() { "espacos-2".into() } else { i }
        },
        prefixo_digitado: texto_de(&c, "prefixoDigitado"),
        tags: c.get("tags").map(|t| t.textos()).unwrap_or_default(),
        data: {
            let d = texto_de(&c, "data");
            if d.is_empty() { "2026-12-16".into() } else { d }
        },
    };
    let mut valores = BTreeMap::new();
    if let Some(Valor::Objeto(pares)) = raiz.get("valores") {
        for (k, v) in pares {
            if let (Ok(indice), Some(texto)) = (k.parse::<u32>(), v.texto()) {
                valores.insert(indice, texto.to_string());
            }
        }
    }
    let snippets = raiz
        .get("snippets")
        .map(|s| s.lista())
        .unwrap_or(&[])
        .iter()
        .map(|s| Snippet {
            nome: texto_de(s, "nome"),
            prefixo: texto_de(s, "prefixo"),
            linguagens: s.get("linguagens").map(|l| l.textos()).unwrap_or_default(),
            descricao: texto_de(s, "descricao"),
            tags: s.get("tags").map(|t| t.textos()).unwrap_or_default(),
            corpo: texto_de(s, "corpo"),
        })
        .collect();
    Ok((contexto, valores, snippets))
}

/// "pedido-item" -> "PedidoItem"; "meu_modulo.py" -> "MeuModulo".
pub fn nome_classe(arquivo: &str) -> String {
    let base = nome_base(arquivo);
    base.split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                Some(primeira) => primeira.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

pub fn nome_base(arquivo: &str) -> String {
    let nome = arquivo.rsplit('/').next().unwrap_or(arquivo);
    match nome.rfind('.') {
        Some(pos) if pos > 0 => nome[..pos].to_string(),
        _ => nome.to_string(),
    }
}

fn variavel(nome: &str, ctx: &Contexto) -> Option<String> {
    let arquivo = ctx.arquivo.rsplit('/').next().unwrap_or(&ctx.arquivo);
    Some(match nome {
        "TM_FILENAME" => arquivo.to_string(),
        "TM_FILENAME_BASE" => nome_base(&ctx.arquivo),
        "TM_DIRECTORY" => ctx
            .arquivo
            .rsplit_once('/')
            .map(|(dir, _)| dir.to_string())
            .unwrap_or_default(),
        "TM_SELECTED_TEXT" => ctx.selecao.clone(),
        "NOME_CLASSE" => nome_classe(&ctx.arquivo),
        "NOME_ARQUIVO_SNAKE" => nome_base(&ctx.arquivo).replace('-', "_"),
        "LINGUAGEM" => ctx.linguagem.clone(),
        "DATA" => ctx.data.clone(),
        "ANO" => ctx.data.chars().take(4).collect(),
        _ => return None,
    })
}

enum Pedaco {
    Literal(String),
    Placeholder { indice: u32, padrao: Option<String>, escolhas: Vec<String> },
    Variavel { nome: String, padrao: Option<String> },
}

/// Quebra o corpo em literais, placeholders ($1, ${1:padrao}, ${1|a,b|})
/// e variáveis ($TM_FILENAME, ${NOME_CLASSE:Reserva}). \$ e \\ escapam.
fn pedacos(corpo: &str, avisos: &mut Vec<String>) -> Vec<Pedaco> {
    let chars: Vec<char> = corpo.chars().collect();
    let mut saida: Vec<Pedaco> = Vec::new();
    let mut literal = String::new();
    let mut i = 0;
    let empurra = |saida: &mut Vec<Pedaco>, literal: &mut String| {
        if !literal.is_empty() {
            saida.push(Pedaco::Literal(std::mem::take(literal)));
        }
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() && matches!(chars[i + 1], '$' | '\\' | '}') {
            literal.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c != '$' {
            literal.push(c);
            i += 1;
            continue;
        }
        // $...
        let resto: String = chars[i + 1..].iter().collect();
        if let Some(interno) = resto.strip_prefix('{') {
            if let Some(fim) = interno.find('}') {
                let conteudo = &interno[..fim];
                empurra(&mut saida, &mut literal);
                saida.push(interpretar_chaves(conteudo, avisos));
                i += 1 + 1 + fim + 1;
                continue;
            }
            avisos.push("placeholder ${ sem fechamento".into());
            literal.push(c);
            i += 1;
            continue;
        }
        let digitos: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digitos.is_empty() {
            empurra(&mut saida, &mut literal);
            saida.push(Pedaco::Placeholder {
                indice: digitos.parse().unwrap_or(0),
                padrao: None,
                escolhas: vec![],
            });
            i += 1 + digitos.len();
            continue;
        }
        let nome: String = resto
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !nome.is_empty() && nome.chars().next().map(|c| !c.is_ascii_digit()).unwrap_or(false) {
            empurra(&mut saida, &mut literal);
            saida.push(Pedaco::Variavel { nome: nome.clone(), padrao: None });
            i += 1 + nome.len();
            continue;
        }
        literal.push(c);
        i += 1;
    }
    empurra(&mut saida, &mut literal);
    saida
}

fn interpretar_chaves(conteudo: &str, avisos: &mut Vec<String>) -> Pedaco {
    let (cabeca, resto) = match conteudo.find(|c| c == ':' || c == '|') {
        Some(pos) => (&conteudo[..pos], Some(&conteudo[pos..])),
        None => (conteudo, None),
    };
    if let Ok(indice) = cabeca.parse::<u32>() {
        match resto {
            Some(r) if r.starts_with('|') => {
                let escolhas: Vec<String> = r
                    .trim_matches('|')
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if escolhas.is_empty() {
                    avisos.push(format!("placeholder ${indice} com lista de escolhas vazia"));
                }
                Pedaco::Placeholder { indice, padrao: None, escolhas }
            }
            Some(r) => Pedaco::Placeholder {
                indice,
                padrao: Some(r[1..].to_string()),
                escolhas: vec![],
            },
            None => Pedaco::Placeholder { indice, padrao: None, escolhas: vec![] },
        }
    } else {
        Pedaco::Variavel {
            nome: cabeca.to_string(),
            padrao: resto.map(|r| r[1..].to_string()),
        }
    }
}

fn unidade_indentacao(ctx: &Contexto) -> &'static str {
    match ctx.indentacao.as_str() {
        "tabs" | "tab" => "\t",
        "espacos-4" => "    ",
        _ => "  ",
    }
}

/// Tabs no início de cada linha do corpo viram a indentação do contexto.
fn adaptar_indentacao(texto: &str, ctx: &Contexto) -> String {
    let unidade = unidade_indentacao(ctx);
    texto
        .split('\n')
        .map(|linha| {
            let tabs = linha.chars().take_while(|c| *c == '\t').count();
            format!("{}{}", unidade.repeat(tabs), &linha[tabs..])
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn expandir(snippet: &Snippet, ctx: &Contexto, valores: &BTreeMap<u32, String>) -> Expansao {
    let mut avisos = Vec::new();
    if snippet.corpo.trim().is_empty() {
        avisos.push("corpo vazio: retalho sem tecido".into());
    }
    let partes = pedacos(&snippet.corpo, &mut avisos);

    // Primeira definição manda no padrão/escolhas de cada índice (espelho).
    let mut definicoes: BTreeMap<u32, (String, Vec<String>)> = BTreeMap::new();
    for parte in &partes {
        if let Pedaco::Placeholder { indice, padrao, escolhas } = parte {
            let entrada = definicoes.entry(*indice).or_insert_with(|| (String::new(), vec![]));
            if entrada.0.is_empty() {
                if let Some(p) = padrao {
                    entrada.0 = p.clone();
                }
            }
            if entrada.1.is_empty() && !escolhas.is_empty() {
                entrada.1 = escolhas.clone();
            }
        }
    }
    let mut resolvidos: BTreeMap<u32, String> = BTreeMap::new();
    for (indice, (padrao, escolhas)) in &definicoes {
        let valor = if *indice == 0 {
            String::new() // $0 é a parada final do cursor
        } else if let Some(v) = valores.get(indice) {
            if !escolhas.is_empty() && !escolhas.contains(v) {
                avisos.push(format!(
                    "valor '{v}' fora das escolhas de ${indice} ({}); usando a primeira",
                    escolhas.join(", ")
                ));
                escolhas[0].clone()
            } else {
                v.clone()
            }
        } else if !escolhas.is_empty() {
            escolhas[0].clone()
        } else if !padrao.is_empty() {
            // padrão pode citar variável: ${1:$NOME_CLASSE}
            expandir_padrao(padrao, ctx, &mut avisos)
        } else {
            avisos.push(format!("placeholder ${indice} sem padrão nem valor: fica vazio"));
            String::new()
        };
        resolvidos.insert(*indice, valor);
    }
    if !definicoes.contains_key(&0) {
        avisos.push("sem $0: o cursor não tem parada final".into());
    }

    let mut texto = String::new();
    for parte in &partes {
        match parte {
            Pedaco::Literal(l) => texto.push_str(l),
            Pedaco::Placeholder { indice, .. } => {
                texto.push_str(resolvidos.get(indice).map(|s| s.as_str()).unwrap_or(""))
            }
            Pedaco::Variavel { nome, padrao } => match variavel(nome, ctx) {
                Some(v) if !v.is_empty() => texto.push_str(&v),
                Some(_) => texto.push_str(padrao.as_deref().unwrap_or("")),
                None => {
                    avisos.push(format!("variável desconhecida: ${nome}"));
                    texto.push_str(padrao.as_deref().unwrap_or(""));
                }
            },
        }
    }
    let texto = adaptar_indentacao(&texto, ctx);

    let placeholders: Vec<Placeholder> = definicoes
        .iter()
        .filter(|(indice, _)| **indice != 0)
        .map(|(indice, (padrao, escolhas))| Placeholder {
            indice: *indice,
            padrao: padrao.clone(),
            escolhas: escolhas.clone(),
            valor_usado: resolvidos.get(indice).cloned().unwrap_or_default(),
        })
        .collect();
    let mut ordem_tab: Vec<u32> = definicoes.keys().copied().filter(|i| *i != 0).collect();
    if definicoes.contains_key(&0) {
        ordem_tab.push(0);
    }

    let (pontos, motivos) = pontuar(snippet, ctx);
    Expansao {
        nome: snippet.nome.clone(),
        prefixo: snippet.prefixo.clone(),
        pontos,
        motivos,
        placeholders,
        ordem_tab,
        texto,
        avisos,
    }
}

fn expandir_padrao(padrao: &str, ctx: &Contexto, avisos: &mut Vec<String>) -> String {
    let mut saida = String::new();
    for parte in pedacos(padrao, avisos) {
        match parte {
            Pedaco::Literal(l) => saida.push_str(&l),
            Pedaco::Variavel { nome, padrao } => match variavel(&nome, ctx) {
                Some(v) if !v.is_empty() => saida.push_str(&v),
                _ => saida.push_str(padrao.as_deref().unwrap_or("")),
            },
            Pedaco::Placeholder { .. } => {}
        }
    }
    saida
}

/// Recomendação: linguagem certa pesa mais, prefixo digitado e tags somam.
pub fn pontuar(snippet: &Snippet, ctx: &Contexto) -> (i32, Vec<String>) {
    let mut pontos = 0;
    let mut motivos = Vec::new();
    if snippet.linguagens.is_empty() {
        pontos += 10;
        motivos.push("serve para qualquer linguagem (+10)".into());
    } else if snippet.linguagens.iter().any(|l| l == &ctx.linguagem) {
        pontos += 50;
        motivos.push(format!("linguagem {} (+50)", ctx.linguagem));
    } else {
        motivos.push(format!("outra linguagem: {} (+0)", snippet.linguagens.join(", ")));
    }
    if !ctx.prefixo_digitado.is_empty() && snippet.prefixo.starts_with(&ctx.prefixo_digitado) {
        pontos += 30;
        motivos.push(format!("prefixo '{}' casa com '{}' (+30)", snippet.prefixo, ctx.prefixo_digitado));
    }
    for tag in &snippet.tags {
        if ctx.tags.contains(tag) {
            pontos += 10;
            motivos.push(format!("tag '{tag}' no contexto (+10)"));
        }
    }
    (pontos, motivos)
}

pub fn processar(json: &str) -> Result<Relatorio, String> {
    let (contexto, valores, snippets) = ler_entrada(json)?;
    // prefixo repetido na mesma linguagem gera aviso no retalho repetido
    let mut vistos: Vec<(String, String)> = Vec::new();
    let mut expansoes: Vec<Expansao> = snippets
        .iter()
        .map(|s| {
            let mut e = expandir(s, &contexto, &valores);
            let linguagens = if s.linguagens.is_empty() {
                vec!["*".to_string()]
            } else {
                s.linguagens.clone()
            };
            for l in linguagens {
                let chave = (s.prefixo.clone(), l);
                if vistos.contains(&chave) {
                    e.avisos.push(format!(
                        "prefixo '{}' repetido para {}: o editor não sabe qual retalho pegar",
                        chave.0, chave.1
                    ));
                } else {
                    vistos.push(chave);
                }
            }
            e
        })
        .collect();
    expansoes.sort_by(|a, b| b.pontos.cmp(&a.pontos).then_with(|| a.nome.cmp(&b.nome)));
    Ok(Relatorio { contexto, expansoes, total_snippets: snippets.len() })
}

pub fn relatorio_texto(r: &Relatorio) -> String {
    let c = &r.contexto;
    let mut linhas = vec![
        format!(
            "Contexto: {} em {} · indentação {} · seleção \"{}\" · data {}",
            c.linguagem, c.arquivo, c.indentacao, c.selecao, c.data
        ),
        format!("{} snippet(s), recomendados nesta ordem:", r.total_snippets),
    ];
    for e in &r.expansoes {
        linhas.push(format!("  [{} pts] {} (prefixo '{}')", e.pontos, e.nome, e.prefixo));
        for m in &e.motivos {
            linhas.push(format!("      · {m}"));
        }
        if !e.ordem_tab.is_empty() {
            linhas.push(format!(
                "      tab: {}",
                e.ordem_tab.iter().map(|i| format!("${i}")).collect::<Vec<_>>().join(" → ")
            ));
        }
        for a in &e.avisos {
            linhas.push(format!("      ! {a}"));
        }
        for linha in e.texto.lines() {
            linhas.push(format!("      | {linha}"));
        }
    }
    linhas.join("\n") + "\n"
}

pub fn relatorio_json(r: &Relatorio) -> String {
    let expansoes: Vec<String> = r
        .expansoes
        .iter()
        .map(|e| {
            let placeholders: Vec<String> = e
                .placeholders
                .iter()
                .map(|p| {
                    format!(
                        "{{\"indice\":{},\"padrao\":\"{}\",\"escolhas\":[{}],\"valorUsado\":\"{}\"}}",
                        p.indice,
                        escapar(&p.padrao),
                        p.escolhas.iter().map(|c| format!("\"{}\"", escapar(c))).collect::<Vec<_>>().join(","),
                        escapar(&p.valor_usado)
                    )
                })
                .collect();
            format!(
                "{{\"nome\":\"{}\",\"prefixo\":\"{}\",\"pontos\":{},\"motivos\":[{}],\"placeholders\":[{}],\"ordemTab\":[{}],\"texto\":\"{}\",\"avisos\":[{}]}}",
                escapar(&e.nome),
                escapar(&e.prefixo),
                e.pontos,
                e.motivos.iter().map(|m| format!("\"{}\"", escapar(m))).collect::<Vec<_>>().join(","),
                placeholders.join(","),
                e.ordem_tab.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","),
                escapar(&e.texto),
                e.avisos.iter().map(|a| format!("\"{}\"", escapar(a))).collect::<Vec<_>>().join(",")
            )
        })
        .collect();
    format!(
        "{{\"contexto\":{{\"linguagem\":\"{}\",\"arquivo\":\"{}\",\"indentacao\":\"{}\",\"data\":\"{}\"}},\"totalSnippets\":{},\"expansoes\":[{}]}}\n",
        escapar(&r.contexto.linguagem),
        escapar(&r.contexto.arquivo),
        escapar(&r.contexto.indentacao),
        escapar(&r.contexto.data),
        r.total_snippets,
        expansoes.join(",")
    )
}
