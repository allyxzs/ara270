"""Gera print.png, demo.gif e logo.svg do ARA 270 (PIL, offline).

O print reflete a UI real: vinho profundo, rosé de vidro, anéis de presença.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
FUNDO, ROSA, CLARO, TEXTO, SUAVE = "#2a0a18", "#e11d63", "#f9a8d4", "#fff1f2", "#f3b8cd"


def fonte(tamanho, negrito=False):
    nome = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
            else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    return ImageFont.truetype(nome, tamanho) if os.path.exists(nome) \
        else ImageFont.load_default()


def cena(largura, altura, progresso=1.0):
    img = Image.new("RGB", (largura, altura), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([largura * .55, -altura * .45, largura * 1.25, altura * .35],
              fill=(136, 19, 55, 170))
    d.ellipse([-largura * .25, altura * .65, largura * .35, altura * 1.3],
              fill=(80, 15, 46, 150))
    m = int(largura * .045)
    d.ellipse([m, m, m + 64, m + 64], fill=ROSA)
    d.text((m + 10, m + 18), "270", font=fonte(24, True), fill="#2a0a18")
    d.text((m + 84, m + 2), "Mulheres em Rede", font=fonte(34, True), fill=TEXTO)
    d.text((m + 84, m + 44), "apoio, carreira e segurança entre mulheres",
           font=fonte(17), fill=SUAVE)
    for i, rotulo in enumerate(["apoio", "carreira", "segurança"]):
        x = largura - m - 330 + i * 112
        d.rounded_rectangle([x, m + 8, x + 100, m + 46], 19,
                            fill=CLARO if i == 0 else (225, 29, 99, 60))
        d.text((x + 12, m + 17), rotulo, font=fonte(14, i == 0),
               fill="#2a0a18" if i == 0 else TEXTO)
    y = m + 100
    d.rounded_rectangle([m, y, largura * .40, y + 190], 26,
                        fill=(255, 255, 255, 14), outline=(249, 168, 212, 90))
    d.text((m + 26, y + 20), "ÍNDICE DA REDE", font=fonte(14, True), fill=SUAVE)
    d.text((m + 26, y + 44), f"{63.5 * progresso:.1f}", font=fonte(80, True), fill=CLARO)
    d.text((m + 26, y + 140), "apoio 40% · carreira 35% · segurança 25%",
           font=fonte(14), fill=SUAVE)
    pilares = [("Apoio", 70.0), ("Carreira", 53.8), ("Segurança", 66.7)]
    x0 = largura * .44
    d.rounded_rectangle([x0, y, largura - m, y + 190], 26,
                        fill=(255, 255, 255, 14), outline=(255, 255, 255, 30))
    for i, (nome, valor) in enumerate(pilares):
        yy = y + 26 + i * 52
        d.text((x0 + 26, yy), nome, font=fonte(17), fill=TEXTO)
        d.text((largura - m - 90, yy), f"{valor:.1f}%", font=fonte(17, True), fill=CLARO)
        d.rounded_rectangle([x0 + 26, yy + 26, largura - m - 26, yy + 38], 6, fill="#4a1228")
        d.rounded_rectangle([x0 + 26, yy + 26,
                             x0 + 26 + (largura - m - x0 - 52) * valor / 100 * progresso,
                             yy + 38], 6, fill=ROSA)
    circulos = [("Círculo Aurora", 86), ("Mães que Estudam", 73),
                ("Empreendedoras", 64), ("Leitura e Escrita", 52)]
    y += 235
    cw = (largura - 2 * m - 48) / 4
    for i, (nome, presenca) in enumerate(circulos):
        x = m + i * (cw + 16)
        d.rounded_rectangle([x, y, x + cw, y + 230], 26,
                            fill=(255, 255, 255, 13), outline=(255, 255, 255, 34))
        cx, cy, r = x + cw / 2, y + 78, 52
        d.ellipse([cx - r, cy - r, cx + r, cy + r], outline="#4a1228", width=13)
        d.arc([cx - r, cy - r, cx + r, cy + r], -90,
              -90 + 360 * presenca / 100 * progresso, fill="#f472b6", width=13)
        d.text((cx - 26, cy - 14), f"{presenca}%", font=fonte(24, True), fill=TEXTO)
        d.text((x + 16, y + 152), nome, font=fonte(16, True), fill=TEXTO)
        d.text((x + 16, y + 180), "presença nos encontros", font=fonte(13), fill=SUAVE)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena(1280, 800).save(os.path.join(ASSETS, "print.png"))
    quadros = [cena(800, 500, p / 11) for p in range(12)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    logo = ('<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160" '
            'viewBox="0 0 160 160"><defs><linearGradient id="g" x1="0" y1="0" '
            'x2="1" y2="1"><stop offset="0" stop-color="#e11d63"/>'
            '<stop offset="1" stop-color="#f9a8d4"/></linearGradient></defs>'
            '<rect width="160" height="160" rx="80" fill="url(#g)"/>'
            '<circle cx="80" cy="80" r="46" fill="none" stroke="#2a0a18" '
            'stroke-width="10" opacity=".75"/>'
            '<circle cx="80" cy="34" r="13" fill="#2a0a18"/>'
            '<circle cx="120" cy="103" r="13" fill="#2a0a18" opacity=".7"/>'
            '<circle cx="40" cy="103" r="13" fill="#2a0a18" opacity=".5"/></svg>\n')
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(logo)
    print("assets gerados: print.png, demo.gif, logo.svg")


if __name__ == "__main__":
    main()
