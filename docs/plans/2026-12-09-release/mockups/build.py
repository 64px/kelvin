#!/usr/bin/env python3
import base64, json, os, shutil, sys

M = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.expanduser('~/Honey/kelvin/crates/app/assets/fonts')
D = json.load(open(M + '/data.json'))
IC = D['icons']
IC.update({
    'SEARCH': '<circle cx="7.25" cy="7.25" r="4.25"/><path d="M10.4 10.4L13.5 13.5"/>',
    'EYE': '<path d="M1.75 8C3.2 5.2 5.4 3.75 8 3.75S12.8 5.2 14.25 8C12.8 10.8 10.6 12.25 8 12.25S3.2 10.8 1.75 8Z"/><circle cx="8" cy="8" r="1.9"/>',
    'INSPECTOR': '<rect x="2.5" y="3" width="11" height="10" rx="1.5"/><path d="M9.5 3V13"/>',
})


def icon(name, cls='i'):
    return f'<svg class="{cls}" viewBox="0 0 16 16"><g fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round">{IC[name]}</g></svg>'


def font_css():
    faces = [('Inter', 400, 'Inter-Regular'), ('Inter', 500, 'Inter-Medium'), ('Inter', 600, 'Inter-SemiBold'), ('IBM Plex Mono', 400, 'IBMPlexMono-Regular')]
    out = []
    for fam, w, f in faces:
        b = base64.b64encode(open(f'{FONTS}/{f}.ttf', 'rb').read()).decode()
        out.append(f'@font-face{{font-family:"{fam}";font-weight:{w};src:url(data:font/ttf;base64,{b}) format("truetype")}}')
    return '\n'.join(out)


TOOLS = [('POINTER', 'Select', 'Esc', 0), None, ('ROUTE', 'Route track', 'X', 1), ('ROUTE_PAIR', 'Route differential pair', '6', 1), None,
         ('LINE', 'Line', '⇧ ⌘ L', 1), ('RECTANGLE', 'Rectangle', '', 1), ('CIRCLE', 'Circle', '⇧ ⌘ C', 1), ('ARC', 'Arc', '⇧ ⌘ A', 1), ('BEZIER', 'Bezier curve', '', 1), ('POLYGON', 'Polygon', '⇧ ⌘ P', 1), None,
         ('ZONE', 'Zone', '⇧ ⌘ Z', 1), ('RULE_AREA', 'Rule area', '⇧ ⌘ K', 0), None, ('TEXT', 'Text', '⇧ ⌘ T', 1), ('RULER', 'Measure', '⇧ ⌘ M', 0), None, ('MORE', 'More tools', '', 0)]
LAYERS = [('F.Silkscreen', 'border-color:#2b2a28', '', 0), ('F.Mask', 'border-color:#e9b9b1', '30%', 0), ('top_layer', 'border-color:var(--top)', '', 1), ('bottom_layer', 'border-color:var(--bottom)', '', 0),
          ('B.Mask', 'border-color:#b7cdf0', '30%', 0), ('B.Silkscreen', 'border-color:#4d4a8f', '', 0), ('Edge.Cuts', None, '', 0)]
ORDER = ['C1', 'C2', 'P101', 'P102', 'P103', 'P104']
INTENT = [('GND', '41 pads', 'Ground pour', 'Stays on the pour', 'high'),
          ('VCC', '52 pads', 'Power rail, 5 V', '0.5 mm, short from U3', 'high'),
          ('/pic_sockets/VCC_PIC', '71 pads', 'Switched power', '0.5 mm, one trunk', 'medium'),
          ('VPP, /VPP/MCLR', '48 pads', 'Programming, 13 V', '0.4 mm clear of logic', 'medium'),
          ('/CLOCK-RB6, /DATA-RB7', '84 pads', 'Clock and data', 'Together, away from VPP', 'high'),
          ('26 other nets', '', 'Signal', '0.25 mm default', 'high')]


BOARDS = {'pic_programmer': dict(src=M + '/board.jpg', w=1440, h=870, bb=dict(x=236, y=0, w=1164, h=798), top='top_layer', bottom='bottom_layer', meta='63 footprints'),
          'StickHub': dict(src=M + '/b-stickhub.jpg', w=380, h=745, bb=dict(x=0, y=0, w=380, h=745), top='F.Cu', bottom='B.Cu', meta='94 footprints'),
          'ecc83-pp': dict(src=M + '/b-ecc83.jpg', w=865, h=760, bb=dict(x=0, y=0, w=865, h=760), top='top_cu', bottom='B.Cu', meta='15 footprints')}
LEDGER = [('Projects', 'The boards you opened last in KiCad'), ('Libraries', "KiCad's stock libraries and your own"), ('Keys', "KiCad's shortcuts, with your changes"), ('Colors', 'Your color theme for boards and schematics'), ('Mouse and trackpad', 'Scroll zooms and the middle button pans, as in KiCad')]
AGENTS = [('Claude Code', '~/.claude.json'), ('Cursor', '~/.cursor/mcp.json'), ('Codex', '~/.codex/config.toml')]
LAYERS_N = {'pic_programmer': 2, 'StickHub': 2, 'ecc83-pp': 2}


def onboard():
    rows = ''.join(f'<div class="lg" style="animation-delay:{d}ms"><div><b>{a}</b><span>{t}</span></div><svg viewBox="0 0 16 16"><path style="animation-delay:{d + 220}ms" d="M4.5 8.4L7 10.8L11.5 5.8"/></svg></div>' for (a, t), d in zip(LEDGER, [0, 50, 90, 120, 145]))
    found = ''.join(f'<b>{n}</b><code>{p}</code>' for n, p in AGENTS)
    boards = ''.join(f'<div class="brow{" on" if n == "pic_programmer" else ""}" data-b="{n}"><i><img src="{b["src"] if n != "pic_programmer" else M + "/board-tight.jpg"}" alt=""></i><div><b>{n}</b><span>{b["meta"]}, {LAYERS_N[n]} copper layers</span></div></div>' for n, b in BOARDS.items())
    s1 = f'<section class="step on" data-s="1"><h1>We found your KiCad.</h1><p class="lead">All of this comes with you. Kelvin only reads your KiCad folder and never changes it.</p>{rows}<span class="btn ghost pick">Choose what comes with you</span></section>'
    s2 = f'<section class="step" data-s="2"><h1>Use AI in Kelvin?</h1><p class="lead">Agents can read your design, run the checks and propose edits. Kelvin works the same without them.</p><div class="ai" id="ai"><div class="opt on" data-ai="1"><b>Use AI agents</b><span>Kelvin adds itself to the agents on this Mac.</span><u></u><div class="found">{found}</div></div><div class="opt" data-ai="0"><b>No AI</b><span>No agent bar, no agent commands, no MCP. You can turn it on later in Preferences.</span><u></u></div></div></section>'
    s3 = f'<section class="step" data-s="3"><h1>Open a board.</h1><p class="lead">Your last boards from KiCad. Pick one.</p>{boards}</section>'
    return f'<div class="obh"><span class="mark">Kelvin</span><span class="dots"><i class="on"></i><i></i><i></i></span></div><div class="steps">{s1}{s2}{s3}</div><div class="go"><span class="btn pri" id="openb">Continue</span><div class="alt"><span class="btn ghost" id="backb" style="visibility:hidden"></span><span class="btn ghost" id="altb">Start fresh</span></div></div>'


def build(name, preset=''):
    t = open(M + '/main.tpl.html').read()
    tools = ''
    for x in TOOLS:
        if not x:
            tools += '<u></u>'
            continue
        on = ' on inked' if x[0] == 'ROUTE' else ''
        tools += f'<span class="ib{on}" data-tip="{x[1]}" data-k="{x[2]}"{" data-ink=1" if x[3] else ""}>{icon(x[0])}</span>'
    layers = ''
    for n, st, op, act in LAYERS:
        sw = f'<i class="sw{" thick" if act else ""}" style="{st}"></i>' if st else '<i class="sw box"></i>'
        layers += f'<div class="row{" sel" if act else ""}" data-l="{n}">{sw}<span class="nm">{n}</span>{f"<span class=\'n fig muted\'>{op}</span>" if op else ""}<span class="eye">{icon("EYE")}</span></div>'
    vrows = ''
    for r in ORDER:
        p = D['parts'][r]
        lib = p['fp'].split(':')[0]
        vrows += f'<div class="v" data-r="{r}"><i class="dia" style="margin-left:4px"></i><span class="ref">{r}</span><span class="msg">Library \'{lib}\' is not in this configuration</span><span class="at mono">{p["x"]:.2f}, {p["y"]:.2f}</span></div>'
    irows = ''
    for n, c, a, w, s in INTENT:
        mark = '<i class="dia"></i>Check' if s == 'medium' else 'Sure'
        irows += f'<div class="ir"><span class="n">{n}<small class="fig">{c}</small></span><span class="sel-f">{a}{icon("CHEVRON_DOWN")}</span><span class="w">{w}</span><span class="c{" med" if s == "medium" else " muted"}">{mark}</span></div>'
    parts = {r: D['parts'][r] for r in ORDER}
    rep = {'FONTS': font_css(), 'BOARD': M + '/board.jpg', 'ONBOARD': onboard(), 'BOARDS': json.dumps(BOARDS), 'TOOLS': tools, 'LAYERS': layers, 'VROWS': vrows, 'IROWS': irows, 'PARTS': json.dumps(parts), 'ORDER': json.dumps(ORDER), 'PRESET': preset,
           'I_UP': icon('MOVE_UP'), 'I_DOWN': icon('MOVE_DOWN'), 'I_HIDE': icon('PANEL_HIDE'), 'I_FWD': icon('FORWARD'), 'I_SIDEBAR': icon('SIDEBAR'), 'I_CHEV': icon('CHEVRON_DOWN'),
           'I_CHECKS': icon('CHECKS'), 'I_SEARCH': icon('SEARCH'), 'I_INSP': icon('INSPECTOR'), 'I_PART': icon('PART')}
    for k, v in rep.items():
        t = t.replace(f'%%{k}%%', v)
    open(f'{M}/{name}.html', 'w').write(t)


src = '/private/tmp/claude-501/-Users-hridyaagrawal-Honey-kelvin/c62e38a1-6d94-4985-a58e-02f46e4c0210/scratchpad/mock/board.jpg'
if os.path.exists(src) and not os.path.exists(M + '/board.jpg'):
    shutil.copy(src, M + '/board.jpg')
if __name__ == '__main__':
    pass
build('main')
OB = "win.classList.add('instant','onboard','no-insp','no-dock');document.querySelector('#tInsp').classList.remove('on');fit();"
build('onboard', OB + "requestAnimationFrame(()=>requestAnimationFrame(()=>win.classList.remove('instant')));")
build('onboard-1', OB)
build('onboard-2', OB + "go(2);")
build('onboard-2no', OB + "go(2);document.querySelectorAll('.opt')[1].click();")
build('onboard-3', OB + "go(3);")
build('onboard-opened', OB + "go(3);openBoard();abar();")
build('main-nodock', "win.classList.add('instant');document.querySelector('#tChecks').click();")
build('main-route', "win.classList.add('instant');document.querySelector('#dtabs span[data-t=route]').click();")
build('main-focus', "win.classList.add('instant');document.querySelector('#tSide').click();document.querySelector('#tInsp').click();document.querySelector('#tChecks').click();")
print('built')
