"""Makes rustyfiles lite's pictures in crates/rf-app/assets/lite/, from rustyfiles' own (which this never changes):

- rustyfiles-lite.svg, rustyfiles-lite-small.svg: the logo with an ember folder and a cream bolt, so lite's icon is told apart
  from rustyfiles' dark one at 16 px on the taskbar, where no word can be read;
- rustyfiles-lite.ico, rustyfiles-lite.png: the app icon, every size rendered from vector (as tools/make_icon.py does);
- rustyfiles-lite-wordmark.svg: the logo beside "rustyfiles" with a small "lite" after it (as tools/make_wordmark.py does);
- splash.gif, splash.webp: rustyfiles' installer and update splash with a small "lite" under the name.

Run it again when upstream changes its logo, wordmark or splash.

    python tools/lite/make_assets.py      (needs Pillow, fonttools, uharfbuzz, and Chrome, Edge or Chromium)
"""
import base64
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageSequence

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))
sys.dont_write_bytecode = True  # (no __pycache__ in tools/)
import make_wordmark  # noqa: E402  (its shaping and drawing of the name)

ASSETS = ROOT / "crates" / "rf-app" / "assets"
OUT = ASSETS / "lite"
FONT = ASSETS / "fonts" / "BricolageGrotesque96pt-SemiBold.otf"
INK, EMBER = make_wordmark.INK, make_wordmark.EMBER

# rustyfiles' dark folder becomes an ember one; the bolt, ember on dark, becomes cream on ember
TINT = {
    'stop-color="#4a4a4f"': 'stop-color="#ffa060"',
    'stop-color="#1c1c1f"': 'stop-color="#c2410c"',
    'stop-color="#2c2c31"': 'stop-color="#ff7a2a"',
    'stop-color="#050506"': 'stop-color="#b8380a"',
    'stop-color="#ffd2a6"/><stop offset="1" stop-color="#ff6a1a"': 'stop-color="#ffffff"/><stop offset="1" stop-color="#ffe7d1"',
}
ICON_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SMALL_MAX = 24
LITE_SIZE = 0.42  # "lite" in the wordmark, as a share of the name's size


def tint(svg):
    for old, new in TINT.items():
        if old not in svg:
            raise SystemExit(f"the logo changed: {old} is not in it any more; update TINT")
        svg = svg.replace(old, new)
    return svg.replace("<!-- rustyfiles logo", "<!-- rustyfiles lite logo (tools/lite/make_assets.py)", 1)


def browser():
    for p in (
        os.environ.get("CHROME", ""),
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        "/opt/pw-browsers/chromium/chrome-linux64/chrome",
        shutil.which("chromium") or "",
        shutil.which("google-chrome") or "",
    ):
        if p and os.path.exists(p):
            return p
    raise SystemExit("Chrome, Edge or Chromium is needed to render the SVG (or set CHROME)")


def render(svg, size, work, exe):
    """One size, rendered by the browser at exactly size x size, transparent."""
    page = Path(work) / f"icon-{size}.html"
    data = base64.b64encode(svg.encode("utf-8")).decode()
    page.write_text(f"<!doctype html><html><body style='margin:0;background:transparent'>"
                    f"<img width='{size}' height='{size}' src='data:image/svg+xml;base64,{data}'></body></html>", encoding="utf-8")
    out = Path(work) / f"icon-{size}.png"
    args = [exe, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
            f"--user-data-dir={Path(work) / 'profile'}", "--default-background-color=00000000",
            f"--window-size={size},{size}", f"--screenshot={out}", page.as_uri()]
    if os.name != "nt":
        args.insert(1, "--no-sandbox")
    subprocess.run(args, check=True, capture_output=True)
    return Image.open(out).convert("RGBA").crop((0, 0, size, size))


def icon(big, small):
    exe = browser()
    work = tempfile.mkdtemp(prefix="rf-lite-icon-")
    try:
        images = [render(small if s <= SMALL_MAX else big, s, work, exe) for s in ICON_SIZES]
        biggest = images[-1]
        # plain BMP frames, as tools/make_icon.py writes them
        biggest.save(OUT / "rustyfiles-lite.ico", sizes=[(s, s) for s in ICON_SIZES], append_images=images[:-1], bitmap_format="bmp")
        biggest.save(OUT / "rustyfiles-lite.png")
    finally:
        shutil.rmtree(work, ignore_errors=True)


def wordmark(logo):
    """make_wordmark.main()'s picture with lite's logo and a small "lite" after the name, on the same baseline."""
    import re

    from fontTools.pens.svgPathPen import SVGPathPen
    from fontTools.pens.transformPen import TransformPen
    from fontTools.ttLib import TTFont

    data = FONT.read_bytes()
    tt = TTFont(FONT)
    glyphs, order = tt.getGlyphSet(), tt.getGlyphOrder()
    size, gap, tracking = make_wordmark.TEXT_SIZE, make_wordmark.GAP, make_wordmark.TRACKING
    baseline = make_wordmark.LOGO_SIZE * 0.80
    x = make_wordmark.LOGO_SIZE + gap
    parts = []
    for word, colour, text_size, before in (("rusty", INK, size, 0.0), ("files", EMBER, size, 0.0), ("lite", INK, size * LITE_SIZE, 0.16 * size)):
        x += before
        scale = text_size / tt["head"].unitsPerEm
        pen = SVGPathPen(glyphs)
        for gid, adv, xo, yo in make_wordmark.shape(data, word):
            t = TransformPen(pen, (scale, 0, 0, -scale, x + xo * scale, baseline - yo * scale))
            glyphs[order[gid]].draw(t)
            x += adv * scale + tracking * text_size
        parts.append(f'<path fill="{colour}" d="{pen.getCommands()}"/>')
    width = x - tracking * size * LITE_SIZE
    m = re.search(r'<svg[^>]*viewBox="([^"]+)"[^>]*>(.*)</svg>', logo, re.S)
    view, body = m.group(1), m.group(2).strip()
    # (the logo's ids get a prefix of their own: the About page draws this beside other SVGs)
    body = re.sub(r'\b(id="|url\(#)', r"\1lite", body)
    out = (
        "<!-- rustyfiles lite wordmark: the logo and the name, letters as outlines (Bricolage Grotesque, SIL OFL 1.1, see ../fonts/OFL.txt). "
        "Made by tools/lite/make_assets.py. -->\n"
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.1f} {make_wordmark.LOGO_SIZE:.0f}">\n'
        f'<svg x="0" y="0" width="{make_wordmark.LOGO_SIZE:.0f}" height="{make_wordmark.LOGO_SIZE:.0f}" viewBox="{view}">\n{body}\n</svg>\n'
        + "\n".join(parts)
        + "\n</svg>\n"
    )
    (OUT / "rustyfiles-lite-wordmark.svg").write_text(out, encoding="utf-8", newline="\n")


def stamp(frame, scale):
    """A small ember "lite" under the name, right-aligned with it. The name ends near x 962 of the 1040 x 600 picture and its
    letters sit between y 270 and 335; the space below is still in every frame, so the GIF stays as small as it was."""
    d = ImageDraw.Draw(frame)
    font = ImageFont.truetype(str(FONT), round(46 * scale))
    right, top = 962 * scale, 346 * scale
    w = d.textlength("lite", font=font)
    d.text((right - w, top), "lite", font=font, fill=EMBER)
    return frame


def splash():
    gif = Image.open(ASSETS / "splash.gif")
    frames, durations = [], []
    for f in ImageSequence.Iterator(gif):
        frames.append(stamp(f.convert("RGB"), gif.size[0] / 1040))
        durations.append(f.info.get("duration", gif.info.get("duration", 70)))
    # one palette for every frame (the first frame's, with the ember of "lite" in it), no dithering: the frames stay alike
    pal = frames[0].quantize(colors=128, method=Image.Quantize.MEDIANCUT)
    out = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in frames]
    out[0].save(OUT / "splash.gif", save_all=True, append_images=out[1:], duration=durations, loop=0, optimize=False, disposal=1)

    webp = Image.open(ASSETS / "splash.webp")
    frames, durations = [], []
    for f in ImageSequence.Iterator(webp):
        frames.append(stamp(f.convert("RGBA"), webp.size[0] / 1040))
        durations.append(f.info.get("duration", 50))
    frames[0].save(OUT / "splash.webp", save_all=True, append_images=frames[1:], duration=durations, loop=0, quality=82, method=6)


def main():
    OUT.mkdir(exist_ok=True)
    big = tint((ASSETS / "rustyfiles.svg").read_text(encoding="utf-8"))
    small = tint((ASSETS / "rustyfiles-small.svg").read_text(encoding="utf-8"))
    (OUT / "rustyfiles-lite.svg").write_text(big, encoding="utf-8", newline="\n")
    (OUT / "rustyfiles-lite-small.svg").write_text(small, encoding="utf-8", newline="\n")
    icon(big, small)
    wordmark(big)
    splash()
    for p in sorted(OUT.iterdir()):
        print(f"{p.relative_to(ROOT)}: {p.stat().st_size} bytes")


if __name__ == "__main__":
    main()
