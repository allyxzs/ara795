//! Servidor web local (só 127.0.0.1) e a página-objeto: a colcha de
//! retalhos costurada — cada snippet é um retalho de tecido com costura
//! tracejada. Sem CDN, sem fonte externa — HTML/CSS/JS inline, offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{relatorio_demo, ENTRADA_DEMO};
use crate::nucleo::{processar, relatorio_json};

pub const PORTA_PADRAO: u16 = 7950;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 795 · Snippets Inteligentes — colcha em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!(
                "{{\"ok\":true,\"agente\":\"ara795\",\"nome\":\"Snippets Inteligentes\",\"versao\":\"1.0.0\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => (200, JSON, relatorio_json(&relatorio_demo())),
        ("POST", "/api/expandir") => match processar(corpo) {
            Ok(r) => (200, JSON, relatorio_json(&r)),
            Err(e) => (
                400,
                JSON,
                format!("{{\"erro\":\"JSON inválido: {}\"}}", crate::json::escapar(&e)),
            ),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/expandir") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const TECIDOS: [&str; 6] = ["#e63946", "#f4a261", "#2a9d8f", "#4361ee", "#9b5de5", "#e9c46a"];

pub fn pagina() -> String {
    let r = relatorio_demo();
    let retalhos: String = r
        .expansoes
        .iter()
        .enumerate()
        .map(|(i, e)| {
            format!(
                "<article class=\"retalho\" style=\"background:{}\"><div class=\"costura\">\
                 <h3>{}</h3><p class=\"meta\">prefixo '{}' · {} pts · tab {}</p>\
                 <pre>{}</pre>{}</div></article>",
                TECIDOS[i % TECIDOS.len()],
                esc(&e.nome),
                esc(&e.prefixo),
                e.pontos,
                e.ordem_tab
                    .iter()
                    .map(|i| format!("${i}"))
                    .collect::<Vec<_>>()
                    .join(" → "),
                esc(&e.texto),
                e.avisos
                    .iter()
                    .map(|a| format!("<p class=\"aviso\">! {}</p>", esc(a)))
                    .collect::<String>()
            )
        })
        .collect();
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 795 — Snippets Inteligentes</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;background:#f3e9d2;color:#4a3520;font-family:Verdana,Geneva,sans-serif}}
.colcha{{max-width:1080px;margin:0 auto;padding:28px 16px 46px}}
h1{{margin:0;font-size:32px}}.sub{{color:#8a7358}}
.grade{{display:grid;grid-template-columns:repeat(auto-fill,minmax(320px,1fr));gap:14px;margin:24px 0}}
.retalho{{border-radius:10px;padding:10px;box-shadow:0 4px 0 rgba(74,53,32,.25)}}
.costura{{border:2.5px dashed #fff8ec;border-radius:8px;padding:14px 16px;color:#fff8ec;height:100%}}
.costura h3{{margin:0 0 4px;font-size:17px}}.meta{{margin:0 0 10px;font-family:'Courier New',monospace;font-size:12.5px;opacity:.92}}
.costura pre{{background:rgba(0,0,0,.22);padding:10px;border-radius:6px;overflow-x:auto;font-size:12px;margin:0;white-space:pre-wrap}}
.aviso{{color:#ffe9a8;font-size:12.5px;margin:8px 0 0}}
.painel{{background:#fffaf0;border:1px solid #e0cfa8;border-radius:12px;padding:18px 24px;margin:18px 0}}
textarea{{width:100%;min-height:200px;background:#fffdf6;border:1px solid #d9c49a;font-family:monospace;font-size:12px;padding:10px;border-radius:8px}}
button{{background:#b5541e;color:#fff;border:0;padding:11px 22px;font-size:15px;border-radius:22px;cursor:pointer}}
pre.saida{{background:#4a3520;color:#f3e9d2;padding:14px;overflow-x:auto;border-radius:8px;font-size:12.5px;white-space:pre-wrap}}
footer{{text-align:center;color:#8a7358;font-size:13px}}
</style></head><body><div class="colcha">
<h1>ARA 795 · Snippets Inteligentes</h1>
<p class="sub">Trechos que se adaptam: placeholders com padrão e escolhas, variáveis do arquivo e da seleção, indentação do contexto — cada snippet um retalho da colcha, recomendado pela linguagem, pelo prefixo digitado e pelas tags. Contexto da demo: {linguagem} em {arquivo}.</p>
<div class="grade">{retalhos}</div>
<section class="painel"><h2>Costure os seus retalhos</h2>
<p>Cole o JSON com <code>contexto</code>, <code>valores</code> e <code>snippets</code> (nome, prefixo, linguagens, tags, corpo com $1, ${{1:padrão}}, ${{1|a,b|}}, $TM_FILENAME, $NOME_CLASSE…):</p>
<textarea id="entrada">{exemplo}</textarea>
<p><button id="btn">Expandir a colcha</button> <span id="resumo"></span></p>
<pre class="saida" id="saida">As expansões aparecem aqui, na ordem recomendada.</pre></section>
<footer>ARA 795 · porta 7950 · só 127.0.0.1, nenhum snippet sai da máquina</footer></div>
<script>
document.getElementById('btn').onclick=async()=>{{
 const r=await fetch('/api/expandir',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:document.getElementById('entrada').value}});
 const d=await r.json();
 if(d.erro){{ document.getElementById('saida').textContent=d.erro; return; }}
 document.getElementById('resumo').textContent=d.totalSnippets+' retalhos costurados';
 document.getElementById('saida').textContent=d.expansoes.map(e=>
   '['+e.pontos+' pts] '+e.nome+" (prefixo '"+e.prefixo+"')\\n"+e.texto+
   e.avisos.map(a=>'\\n  ! '+a).join('')).join('\\n\\n');
}};
</script></body></html>"##,
        linguagem = esc(&r.contexto.linguagem),
        arquivo = esc(&r.contexto.arquivo),
        retalhos = retalhos,
        exemplo = esc(ENTRADA_DEMO),
    )
}
