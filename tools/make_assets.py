#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a colcha de retalhos
da demo, um retalho costurado por snippet; o GIF costura retalho a retalho
na ordem recomendada."""
from PIL import Image, ImageDraw, ImageFont
import os

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460


def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()


# (nome, prefixo, pontos, placeholders, avisos, cor) — dados reais da demo
RETALHOS = [
    ("Classe com método", "classe", 90, 4, 0, (230, 57, 70)),
    ("Retalho quebrado", "classe", 90, 1, 4, (244, 162, 97)),
    ("Cabeçalho de arquivo", "cabecalho", 60, 1, 0, (42, 157, 143)),
    ("Log com contexto", "log", 10, 1, 0, (67, 97, 238)),
    ("Teste Rust", "teste", 10, 3, 0, (155, 93, 229)),
    ("Função Python", "def", 0, 3, 0, (233, 196, 106)),
]


def costura(d, caixa):
    x0, y0, x1, y1 = caixa
    for x in range(x0, x1 - 8, 16):
        d.line([x, y0, x + 9, y0], fill=(255, 248, 236), width=3)
        d.line([x, y1, x + 9, y1], fill=(255, 248, 236), width=3)
    for y in range(y0, y1 - 8, 16):
        d.line([x0, y, x0, y + 9], fill=(255, 248, 236), width=3)
        d.line([x1, y, x1, y + 9], fill=(255, 248, 236), width=3)


def cena(quadro=11):
    img = Image.new("RGB", (W, H), (243, 233, 210))
    d = ImageDraw.Draw(img)
    d.text((410, 40), "ARA 795 · Snippets Inteligentes", font=fonte(29, True),
           fill=(74, 53, 32), anchor="mm")
    d.text((410, 72), "typescript em src/pedido-item.ts — 6 retalhos na ordem recomendada",
           font=fonte(14), fill=(138, 115, 88), anchor="mm")
    for i, (nome, prefixo, pontos, ph, avisos, cor) in enumerate(RETALHOS):
        if quadro < i * 1.8:
            continue
        x = 46 + (i % 3) * 248
        y = 96 + (i // 3) * 152
        d.rounded_rectangle([x, y, x + 232, y + 136], radius=10, fill=cor)
        costura(d, (x + 10, y + 10, x + 222, y + 126))
        d.text((x + 22, y + 34), nome, font=fonte(15, True), fill=(255, 248, 236))
        d.text((x + 22, y + 62), f"prefixo '{prefixo}' · {pontos} pts",
               font=fonte(13), fill=(255, 248, 236))
        d.text((x + 22, y + 88), f"{ph} placeholder(s) · {avisos} aviso(s)",
               font=fonte(13), fill=(255, 248, 236))
    d.text((410, 432), "costura tracejada = placeholders que se adaptam (127.0.0.1:7950)",
           font=fonte(13), fill=(138, 115, 88), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena().save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q) for q in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=200, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()
