<p align="center"><img src="assets/demo.gif" alt="ARA 795 — colcha de retalhos sendo costurada retalho a retalho" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 795: retalhos costurados com $1 $2 $3 $0" width="150"></p>

# ARA 795 · Snippets Inteligentes

> **Trechos que se adaptam: cada snippet é um retalho que já nasce no tamanho do contexto.**

Biblioteca de snippets local e privada, em Rust (só biblioteca padrão,
zero crates externas), com placeholders, escolhas e variáveis de contexto
no estilo dos editores — e um motor de expansão que adapta o trecho ao
arquivo, à seleção e à indentação do momento, recomendando os retalhos
certos para a linguagem, o prefixo digitado e as tags do contexto.

## O que ele faz

- **Placeholders completos**: `$1`, `${1:padrão}`, `${1|a,b,c|}` (escolha),
  `$0` (parada final do cursor), espelho (o mesmo índice repete o valor),
  ordem de tabulação e escapes `\$`/`\\`. Valor fora das escolhas, índice
  sem padrão nem valor e falta de `$0` viram avisos, não surpresas.
- **Variáveis de contexto**: `$TM_FILENAME`, `$TM_FILENAME_BASE`,
  `$TM_DIRECTORY`, `$TM_SELECTED_TEXT`, `$NOME_CLASSE`
  (`pedido-item.ts` → `PedidoItem`), `$NOME_ARQUIVO_SNAKE`, `$LINGUAGEM`,
  `$DATA`/`$ANO` — inclusive dentro do padrão: `${1:$NOME_CLASSE}`.
  Variável desconhecida é apontada.
- **Indentação adaptada**: tabs no início das linhas do corpo viram
  `espacos-2`, `espacos-4` ou `tabs`, conforme o contexto.
- **Recomendação**: linguagem certa (+50), snippet universal (+10),
  prefixo que casa com o digitado (+30) e tags do contexto (+10 cada),
  com os motivos listados. Prefixo repetido na mesma linguagem é avisado.

## Demo conferida

`./bin/ara795 demo` (biblioteca fictícia fixa, idêntica a
[`exemplo/snippets.json`](exemplo/snippets.json), data de referência
2026-12-16; os `valores` da entrada valem para a expansão inteira):

```text
Contexto: typescript em src/pedido-item.ts · indentação espacos-2 · seleção "total" · data 2026-12-16
6 snippet(s), recomendados nesta ordem:
  [90 pts] Classe com método (prefixo 'classe')
      · linguagem typescript (+50)
      · prefixo 'classe' casa com 'cl' (+30)
      · tag 'classe' no contexto (+10)
      tab: $1 → $2 → $3 → $4 → $0
      | export class PedidoItem {
      |   private campo = total;
      | 
      |   calcularTotal(): number {
      |     return this.campo;
      |   }
      | }
  [90 pts] Retalho quebrado (prefixo 'classe')
      · linguagem typescript (+50)
      · prefixo 'classe' casa com 'cl' (+30)
      · tag 'classe' no contexto (+10)
      tab: $1
      ! placeholder $1 sem padrão nem valor: fica vazio
      ! sem $0: o cursor não tem parada final
      ! variável desconhecida: $USUARIO_SECRETO
      ! prefixo 'classe' repetido para typescript: o editor não sabe qual retalho pegar
      | class  { dono = ; }
  [60 pts] Cabeçalho de arquivo (prefixo 'cabecalho')
      · linguagem typescript (+50)
      · tag 'classe' no contexto (+10)
      tab: $1 → $0
      | // pedido-item.ts — gerado em 2026-12-16
      | // TODO: descrever o módulo
  [10 pts] Log com contexto (prefixo 'log')
      · serve para qualquer linguagem (+10)
      tab: $1 → $0
      | console.log('[pedido-item]', valor);
  [10 pts] Teste Rust (prefixo 'teste')
      · outra linguagem: rust (+0)
      · tag 'teste' no contexto (+10)
      tab: $1 → $2 → $3 → $0
      | #[test]
      | fn comportamento() {
      |   let resultado = calcularTotal();
      |   assert_eq!(resultado, private);
      | }
  [0 pts] Função Python com docstring (prefixo 'def')
      · outra linguagem: python (+0)
      tab: $1 → $2 → $3 → $0
      | def nome(calcularTotal: int) -> int:
      |   """private"""
      |   return calcularTotal
```

<p align="center"><img src="assets/print.png" alt="Print da colcha com um retalho por snippet" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Gráfico da colcha: pontos e placeholders de cada retalho" width="760"></p>

## Como rodar

Rust estável (cargo), sem baixar crate alguma:

```sh
./bin/ara795 demo                        # expande a biblioteca de demonstração
./bin/ara795 expandir exemplo/snippets.json
./bin/ara795 expandir meu.json --json    # relatório em JSON
./bin/ara795 grafico assets/grafico.svg
./bin/ara795 serve                       # http://127.0.0.1:7950
make test                                # cargo test
make check                               # testes + gráfico byte a byte + demo
```

A entrada é um JSON com `contexto` (linguagem, arquivo, seleção,
indentação, prefixoDigitado, tags, data), `valores` por índice de
placeholder e a lista de `snippets` (nome, prefixo, linguagens, descrição,
tags, corpo) — veja [`exemplo/snippets.json`](exemplo/snippets.json).

## API local

Servidor só em `127.0.0.1:7950`, sem rede externa:

| Rota | O que faz |
| --- | --- |
| `GET /` | a colcha de retalhos interativa |
| `GET /api/health` | `{"ok":true,"agente":"ara795","porta":7950}` |
| `GET /api/demo` | expansões da demo em JSON |
| `POST /api/expandir` | corpo = JSON de entrada; devolve expansões recomendadas |

## Testes

8 testes de integração (`cargo test`) cobrindo a demo (recomendação,
expansão, indentação, avisos do retalho quebrado), nome de classe a partir
do arquivo, espelho/escolha/escape, variáveis, JSON inválido, determinismo
do gráfico e as rotas (health/demo/POST/página/404/400).

## Privacidade

Tudo roda na sua máquina: servidor apenas em `127.0.0.1`, nenhum dado sai,
sem contas, sem telemetria, sem CDN. A sintaxe segue o espírito dos
snippets do VS Code (placeholders, escolhas e variáveis `TM_*`), sem as
transformações por regex — o que não é suportado vira aviso explícito.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
