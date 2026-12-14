// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Crosshair shapes, shared by the overlay window and the settings page. Each shape returns simple
// parts measured in screen pixels around the centre: s = half the size, g = gap, t = thickness.
//   ['l', x1, y1, x2, y2] line · ['o', r] ring · ['d', r] dot · ['p', path] outline · ['f', path] filled

const arms = (s, g, sides = 'trbl') => [
  sides.includes('t') && ['l', 0, -g, 0, -s],
  sides.includes('r') && ['l', g, 0, s, 0],
  sides.includes('b') && ['l', 0, g, 0, s],
  sides.includes('l') && ['l', -g, 0, -s, 0]
].filter(Boolean)
const diag = (s, g) => {
  const a = s * 0.7071, b = g * 0.7071
  return [['l', -a, -a, -b, -b], ['l', a, -a, b, -b], ['l', a, a, b, b], ['l', -a, a, -b, b]]
}
const dot = (t) => ['d', Math.max(1, t * 0.9)]
const poly = (pts) => 'M' + pts.map((p) => p.map((n) => n.toFixed(2)).join(' ')).join('L') + 'Z'
const ngon = (n, r, rot = -90) => poly(Array.from({ length: n }, (_, i) => {
  const a = ((rot + (360 / n) * i) * Math.PI) / 180
  return [r * Math.cos(a), r * Math.sin(a)]
}))
const arc = (r, a0, a1) => {
  const p = (a) => [r * Math.cos((a * Math.PI) / 180), r * Math.sin((a * Math.PI) / 180)]
  const [x0, y0] = p(a0), [x1, y1] = p(a1)
  return `M${x0.toFixed(2)} ${y0.toFixed(2)}A${r} ${r} 0 0 1 ${x1.toFixed(2)} ${y1.toFixed(2)}`
}

export const RETICLES = [
  ['cross', 'Cruz', 'Cross', (s) => arms(s, 0)],
  ['cross-gap', 'Cruz con hueco', 'Gap cross', (s, g) => arms(s, g)],
  ['cross-dot', 'Cruz y punto', 'Cross & dot', (s, g, t) => [...arms(s, g), dot(t)]],
  ['mini-cross', 'Cruz mini', 'Mini cross', (s, g) => arms(s * 0.55, Math.min(g, s * 0.3))],
  ['dot', 'Punto', 'Dot', (s) => [['d', Math.max(1.5, s * 0.22)]]],
  ['micro-dot', 'Punto mini', 'Micro dot', (s, g, t) => [['d', Math.max(1, t * 0.75)]]],
  ['t-shape', 'T', 'T shape', (s, g) => arms(s, g, 'rbl')],
  ['t-inverted', 'T invertida', 'Upside-down T', (s, g) => arms(s, g, 'trl')],
  ['t-dot', 'T con punto', 'T & dot', (s, g, t) => [...arms(s, g, 'rbl'), dot(t)]],
  ['x', 'Equis', 'X', (s) => diag(s, 0)],
  ['x-gap', 'Equis con hueco', 'Gap X', (s, g) => diag(s, g)],
  ['x-dot', 'Equis y punto', 'X & dot', (s, g, t) => [...diag(s, g), dot(t)]],
  ['star', 'Estrella', 'Star', (s, g) => [...arms(s, g), ...diag(s * 0.75, g)]],
  ['asterisk', 'Asterisco', 'Asterisk', (s, g) => [0, 60, 120, 180, 240, 300].map((a) => {
    const r = ((a - 90) * Math.PI) / 180
    return ['l', g * Math.cos(r), g * Math.sin(r), s * Math.cos(r), s * Math.sin(r)]
  })],
  ['circle', 'Círculo', 'Circle', (s) => [['o', s * 0.8]]],
  ['circle-dot', 'Círculo y punto', 'Circle & dot', (s, g, t) => [['o', s * 0.8], dot(t)]],
  ['ring-small', 'Anillo pequeño', 'Small ring', (s, g, t) => [['o', Math.max(t * 1.5, s * 0.35)]]],
  ['ring-dot', 'Anillo y punto', 'Ring & dot', (s, g, t) => [['o', Math.max(t * 2, s * 0.4)], dot(t)]],
  ['double-ring', 'Doble anillo', 'Double ring', (s, g, t) => [['o', s * 0.85], ['o', Math.max(t * 2, s * 0.4)]]],
  ['circle-cross', 'Círculo y cruz', 'Circle & cross', (s, g) => [['o', s * 0.55], ...arms(s, Math.max(g, s * 0.35))]],
  ['sniper', 'Francotirador', 'Sniper', (s) => [['o', s * 0.72], ...arms(s, 0)]],
  ['scope', 'Mira telescópica', 'Scope', (s, g, t) => [['o', s * 0.85], ...arms(s * 0.85, Math.max(g, s * 0.3)), dot(t)]],
  ['mil-dot', 'Mil-dot', 'Mil-dot', (s, g, t) => {
    const out = arms(s, 0)
    for (const k of [1, 2, 3]) {
      const d = (s * k) / 3.4, h = Math.max(t * 1.2, s * 0.08)
      out.push(['l', -h, d, h, d], ['l', -h, -d, h, -d], ['l', d, -h, d, h], ['l', -d, -h, -d, h])
    }
    return out
  }],
  ['dashed-circle', 'Círculo partido', 'Split circle', (s, g, t) => [0, 90, 180, 270].map((a) => ['p', arc(s * 0.8, a + 12, a + 78)]).concat([dot(t)])],
  ['brackets', 'Corchetes', 'Brackets', (s) => {
    const w = s * 0.35
    return [['p', `M${-s + w} ${-s * 0.7}H${-s}V${s * 0.7}H${-s + w}`], ['p', `M${s - w} ${-s * 0.7}H${s}V${s * 0.7}H${s - w}`]]
  }],
  ['brackets-dot', 'Corchetes y punto', 'Brackets & dot', (s, g, t) => {
    const w = s * 0.35
    return [['p', `M${-s + w} ${-s * 0.7}H${-s}V${s * 0.7}H${-s + w}`], ['p', `M${s - w} ${-s * 0.7}H${s}V${s * 0.7}H${s - w}`], dot(t)]
  }],
  ['parens', 'Paréntesis', 'Parentheses', (s, g, t) => [['p', arc(s * 0.8, 120, 240)], ['p', arc(s * 0.8, -60, 60)], dot(t)]],
  ['corners', 'Esquinas', 'Corners', (s) => {
    const c = s * 0.4
    return [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => ['p', `M${x * s} ${y * (s - c)}V${y * s}H${x * (s - c)}`])
  }],
  ['corners-dot', 'Esquinas y punto', 'Corners & dot', (s, g, t) => {
    const c = s * 0.4
    return [...[[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => ['p', `M${x * s} ${y * (s - c)}V${y * s}H${x * (s - c)}`]), dot(t)]
  }],
  ['square', 'Cuadrado', 'Square', (s) => [['p', poly([[-s * 0.7, -s * 0.7], [s * 0.7, -s * 0.7], [s * 0.7, s * 0.7], [-s * 0.7, s * 0.7]])]]],
  ['square-dot', 'Cuadrado y punto', 'Square & dot', (s, g, t) => [['p', poly([[-s * 0.6, -s * 0.6], [s * 0.6, -s * 0.6], [s * 0.6, s * 0.6], [-s * 0.6, s * 0.6]])], dot(t)]],
  ['diamond', 'Rombo', 'Diamond', (s) => [['p', ngon(4, s * 0.85)]]],
  ['diamond-dot', 'Rombo y punto', 'Diamond & dot', (s, g, t) => [['p', ngon(4, s * 0.85)], dot(t)]],
  ['triangle', 'Triángulo', 'Triangle', (s) => [['p', ngon(3, s * 0.85)]]],
  ['triangle-dot', 'Triángulo y punto', 'Triangle & dot', (s, g, t) => [['p', ngon(3, s * 0.85)], dot(t)]],
  ['hexagon', 'Hexágono', 'Hexagon', (s, g, t) => [['p', ngon(6, s * 0.8, 0)], dot(t)]],
  ['chevron', 'Flecha arriba', 'Chevron up', (s) => [['p', `M${-s * 0.7} ${s * 0.35}L0 ${-s * 0.35}L${s * 0.7} ${s * 0.35}`]]],
  ['chevron-down', 'Flecha abajo', 'Chevron down', (s) => [['p', `M${-s * 0.7} ${-s * 0.35}L0 ${s * 0.35}L${s * 0.7} ${-s * 0.35}`]]],
  ['arrow', 'Punta', 'Arrowhead', (s) => [['f', `M0 0L${-s * 0.45} ${s * 0.8}L0 ${s * 0.55}L${s * 0.45} ${s * 0.8}Z`]]],
  ['horizontal', 'Línea horizontal', 'Horizontal line', (s, g) => arms(s, g, 'rl')],
  ['vertical', 'Línea vertical', 'Vertical line', (s, g) => arms(s, g, 'tb')],
  ['plus-thick', 'Cruz gruesa', 'Bold plus', (s) => [['f', poly([[-s * 0.2, -s * 0.7], [s * 0.2, -s * 0.7], [s * 0.2, -s * 0.2], [s * 0.7, -s * 0.2], [s * 0.7, s * 0.2], [s * 0.2, s * 0.2], [s * 0.2, s * 0.7], [-s * 0.2, s * 0.7], [-s * 0.2, s * 0.2], [-s * 0.7, s * 0.2], [-s * 0.7, -s * 0.2], [-s * 0.2, -s * 0.2]])]]]
].map(([id, es, en, draw]) => ({ id, es, en, draw }))

export const COLORS = [
  ['#00ff66', 'Verde', 'Green'], ['#ff2d3d', 'Rojo', 'Red'], ['#00e5ff', 'Cian', 'Cyan'], ['#ffe600', 'Amarillo', 'Yellow'],
  ['#ff00e6', 'Magenta', 'Magenta'], ['#ffffff', 'Blanco', 'White'], ['#ff8a00', 'Naranja', 'Orange'], ['#9b5cff', 'Morado', 'Purple'],
  ['#2f7bff', 'Azul', 'Blue'], ['#ff66b3', 'Rosa', 'Pink'], ['#b6ff00', 'Lima', 'Lime'], ['#000000', 'Negro', 'Black']
]

function parts(list, color, width, fill, key) {
  return list.map((p, i) => {
    const k = `${key}${i}`
    if (p[0] === 'l') return <line key={k} x1={p[1]} y1={p[2]} x2={p[3]} y2={p[4]} stroke={color} strokeWidth={width} strokeLinecap="butt" />
    if (p[0] === 'o') return <circle key={k} r={p[1]} fill="none" stroke={color} strokeWidth={width} />
    if (p[0] === 'd') return <circle key={k} r={p[1] + fill} fill={color} />
    if (p[0] === 'p') return <path key={k} d={p[1]} fill="none" stroke={color} strokeWidth={width} strokeLinejoin="miter" />
    return <path key={k} d={p[1]} fill={color} stroke={fill ? color : 'none'} strokeWidth={fill * 2} />
  })
}

/**
 * Draws a crosshair. `cfg` holds style, color, size, thickness, gap, opacity, outline (the
 * crosshair* settings without the prefix). `scale` turns screen pixels into CSS pixels.
 */
export function Reticle({ cfg, box = 200, scale = 1, className }) {
  const shape = RETICLES.find((r) => r.id === cfg.style) ?? RETICLES[1]
  const s = cfg.size / 2, t = cfg.thickness
  const list = shape.draw(s, Math.min(cfg.gap, s * 0.8), t)
  const h = box / 2
  return (
    <svg className={className} width={box * scale} height={box * scale} viewBox={`${-h} ${-h} ${box} ${box}`} style={{ opacity: cfg.opacity / 100 }} aria-hidden="true">
      {cfg.outline && <g>{parts(list, '#000', t + 2, 1, 'o')}</g>}
      <g>{parts(list, cfg.color, t, 0, 'c')}</g>
    </svg>
  )
}

/** The crosshair* settings as the Reticle's cfg. */
export const fromPrefs = (p) => ({ style: p.crosshairStyle, color: p.crosshairColor, size: p.crosshairSize, thickness: p.crosshairThickness, gap: p.crosshairGap, opacity: p.crosshairOpacity, outline: p.crosshairOutline })
