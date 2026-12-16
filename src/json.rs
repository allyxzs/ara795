//! Parser JSON mínimo (só stdlib) — o suficiente para ler a biblioteca de
//! snippets e o corpo do POST, e escapar strings na saída.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(String),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> &[Valor] {
        match self {
            Valor::Lista(l) => l,
            _ => &[],
        }
    }
    pub fn textos(&self) -> Vec<String> {
        self.lista()
            .iter()
            .filter_map(|v| v.texto().map(|s| s.to_string()))
            .collect()
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("sobrou conteúdo na posição {}", p.pos));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
        }
    }
    fn espiar(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        self.espacos();
        if self.espiar() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}' na posição {}", b as char, self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar() {
            Some(b'{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.espacos();
                if self.espiar() == Some(b'}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    self.espacos();
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.espiar() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperava ',' ou '}}' na posição {}", self.pos)),
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.espacos();
                if self.espiar() == Some(b']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.espiar() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperava ',' ou ']' na posição {}", self.pos)),
                    }
                }
            }
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => self.literal("true", Valor::Bool(true)),
            Some(b'f') => self.literal("false", Valor::Bool(false)),
            Some(b'n') => self.literal("null", Valor::Nulo),
            Some(b'-' | b'0'..=b'9') => self.numero(),
            outro => Err(format!("valor inesperado na posição {}: {:?}", self.pos, outro.map(|b| b as char))),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
        {
            self.pos += 1;
        }
        Ok(Valor::Numero(String::from_utf8_lossy(&self.bytes[inicio..self.pos]).into_owned()))
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = self.espiar().ok_or("texto sem fechamento")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = self.espiar().ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = |p: &mut Self| -> Result<u32, String> {
                                let s = p.bytes.get(p.pos..p.pos + 4).ok_or("\\u incompleto")?;
                                let s = std::str::from_utf8(s).map_err(|_| "\\u inválido")?;
                                p.pos += 4;
                                u32::from_str_radix(s, 16).map_err(|_| "\\u inválido".to_string())
                            };
                            let mut codigo = hex(self)?;
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes[self.pos..].starts_with(b"\\u")
                            {
                                self.pos += 2;
                                let baixo = hex(self)?;
                                codigo = 0x10000 + ((codigo - 0xD800) << 10) + (baixo - 0xDC00);
                            }
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape desconhecido".into()),
                    }
                }
                _ => {
                    // copia o caractere UTF-8 inteiro
                    let resto = &self.bytes[self.pos - 1..];
                    let s = std::str::from_utf8(resto).map_err(|_| "UTF-8 inválido")?;
                    let c = s.chars().next().ok_or("UTF-8 inválido")?;
                    out.push(c);
                    self.pos += c.len_utf8() - 1;
                }
            }
        }
    }
}
