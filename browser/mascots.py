"""Nivra artwork shared by source builds and installed interface updates."""
from pathlib import Path

HERE = Path(__file__).resolve().parent
FORK = HERE / "fork"


def artwork():
    logo = (HERE / "nivra-browser.svg").read_text()
    paths = logo.split(">", 1)[1].split("</svg>")[0]

    def canvas(width, height, body):
        return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
                f'viewBox="0 0 {width} {height}">{body}</svg>').encode()

    def lynx(x, y, size):
        return f'<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="30 8 512 512">{paths}</svg>'

    offline = canvas(220, 160, lynx(40, 0, 132) + """
        <g stroke-linecap="round" fill="none">
          <path stroke="#984549" stroke-width="5" d="M53 109C-4 93 4 139 66 139M154 139C215 139 222 94 166 108"/>
          <path stroke="#ffad44" stroke-width="3" d="M108 132l-3 -5m9 6l4 -6m-9 19l-2 5"/>
          <path stroke="#754050" stroke-width="4" d="M88 135h10m-10 8h10"/>
        </g>
        <path fill="#e5544b" d="M89 128v22H76a11 11 0 0 1 0-22ZM129 128v22h15a11 11 0 0 0 0-22Z"/>""")
    shield = '<path fill="#87313d" stroke="#ffeac8" stroke-width="4" d="M142 78l33 12q0 48-33 62-33-14-33-62Z"/>'
    warning = shield + '<path stroke="#ffc876" stroke-width="8" stroke-linecap="round" d="M142 98v17m0 14v1"/>'
    lock = shield + '<path fill="none" stroke="#ffc876" stroke-width="5" d="M133 110v-7a9 9 0 0 1 18 0v7"/><rect x="128" y="110" width="28" height="21" rx="4" fill="#ffc876"/>'
    qr = (FORK / "sync-qr.svg").read_text()
    return {
        "logo": logo.encode(),
        "png": (FORK / "lynx.png").read_bytes(),
        "gif": (FORK / "lynx.gif").read_bytes(),
        "disabled": logo.replace("#e5544b", "#666574").replace("#ffb452", "#9998a5").replace("#ffeac8", "#dddde4").encode(),
        "offline": offline,
        "warning": canvas(180, 160, lynx(0, 0, 150) + warning),
        "lock": canvas(180, 160, lynx(0, 0, 150) + lock),
        "qr": canvas(272, 115, qr + lynx(122, 2, 110) + lynx(121, 67, 19)),
    }


def replacements(source=False):
    assets = artwork()
    result = {}
    for line in (FORK / "mascots.txt").read_text().splitlines():
        variant, package_path, tree_path = line.split()
        result[tree_path if source else package_path] = assets[variant]
    return result
