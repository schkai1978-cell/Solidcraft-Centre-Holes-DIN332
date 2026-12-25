// Draws docs/form-a.svg to docs/form-d.svg to scale from the plugin's dimensions: size 4 x 8.5 and M8.
import { writeFileSync } from "node:fs";
const S = 24, x0 = 165, cy = 222, r3 = Math.sqrt(3);
const d1 = 4, d2 = 8.5, d3 = 12.5;
const INK = "#1f2933", DIM = "#b45f00";
const n = (v) => Math.round(v * 100) / 100;
const line = (x1, y1, x2, y2, extra = "") => `<line x1="${n(x1)}" y1="${n(y1)}" x2="${n(x2)}" y2="${n(y2)}" ${extra}/>`;
const text = (x, y, s, anchor = "middle") =>
  `<text x="${n(x)}" y="${n(y)}" text-anchor="${anchor}" stroke="#fff" stroke-width="7" stroke-linejoin="round" paint-order="stroke">${s}</text>`;
const arrows = `marker-start="url(#a)" marker-end="url(#a)"`;

function draw(form) {
  const B = form === "B", t = B ? 8.6 : 7.4, mouth = B ? d3 : d2;
  const b = B ? (d3 - d2) / 2 / r3 : 0;
  const cone = b + ((d2 - d1) / 2) * r3, tip = t - d1 / 2 / r3;
  const X = (x) => x0 + x * S, Y = (y) => cy - y * S;
  const half = [[0, mouth / 2], ...(B ? [[b, d2 / 2]] : []), [cone, d1 / 2], [tip, d1 / 2], [t, 0]];
  const pts = [...half, ...half.slice(0, -1).reverse().map(([x, y]) => [x, -y])].map(([x, y]) => `${n(X(x))},${n(Y(y))}`).join(" ");
  const o = [];
  o.push(`<rect width="512" height="512" fill="#fff"/>`);
  o.push(`<rect x="${x0}" y="36" width="327" height="372" fill="#e9edf1"/><rect x="${x0}" y="36" width="327" height="372" fill="url(#h)"/>`);
  o.push(`<g stroke="${INK}" stroke-width="4" fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="M492 36H${x0}V408H492"/><polygon points="${pts}" fill="#fff"/>`);
  if (B) o.push(line(X(b), Y(d2 / 2), X(b), Y(-d2 / 2), `stroke-width="2"`));
  o.push(line(X(cone), Y(d1 / 2), X(cone), Y(-d1 / 2), `stroke-width="2"`), line(X(tip), Y(d1 / 2), X(tip), Y(-d1 / 2), `stroke-width="2"`), `</g>`);
  o.push(`<g stroke="${INK}" stroke-width="1.6" stroke-dasharray="16 5 3 5">${line(20, cy, 502, cy)}</g>`);
  o.push(`<g stroke="${DIM}" stroke-width="2.2" fill="none">`);
  const labels = [];
  const dia = (d, xDim, from, name) => {
    for (const s of [1, -1]) o.push(line(X(from) - 4, Y((s * d) / 2), xDim - 8, Y((s * d) / 2), `stroke-width="1.4"`));
    o.push(line(xDim, Y(d / 2), xDim, Y(-d / 2), arrows));
    labels.push(text(xDim, cy + 46, name));
  };
  if (B) { dia(d3, 48, 0, "d3"); dia(d2, 110, b, "d2"); } else dia(d2, 90, 0, "d2");
  const xr = X(t) + 38;
  for (const s of [1, -1]) o.push(line(X(tip) + 4, Y((s * d1) / 2), xr + 8, Y((s * d1) / 2), `stroke-width="1.4"`));
  o.push(line(xr, Y(d1 / 2), xr, Y(-d1 / 2), arrows));
  labels.push(text(xr + 12, cy - 10, "d1", "start"));
  o.push(line(x0, 412, x0, 462, `stroke-width="1.4"`), line(X(t), cy + 6, X(t), 462, `stroke-width="1.4"`), line(x0, 452, X(t), 452, arrows));
  labels.push(text((x0 + X(t)) / 2, 490, "t"));
  const apex = X(b + (d2 / 2) * r3), R = 118, ax = apex - R * (r3 / 2);
  o.push(`<path d="M${n(ax)} ${n(cy - R / 2)}A${R} ${R} 0 0 0 ${n(ax)} ${n(cy + R / 2)}" ${arrows}/>`);
  labels.push(text(apex - R, cy + 10, "60°"));
  o.push(line(X((tip + t) / 2), Y(-d1 / 4), 398, 330, `marker-start="url(#a)"`));
  labels.push(text(420, 356, "120°"));
  if (B) { o.push(line(X(b / 2), Y((d2 + d3) / 4), 262, 78, `marker-start="url(#a)"`)); labels.push(text(296, 80, "120°")); }
  o.push(`</g><g font-family="Arial, Helvetica, sans-serif" font-size="30" font-weight="700" fill="${DIM}">${labels.join("")}</g>`);
  return svg(form, o);
}

function svg(form, o) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">
<title>Centre hole DIN 332, form ${form}</title>
<defs><pattern id="h" width="14" height="14" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="14" stroke="#9aa5b1" stroke-width="2"/></pattern>
<marker id="a" viewBox="0 0 10 10" refX="9.5" refY="5" markerWidth="14" markerHeight="14" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path d="M0 1.8L10 5L0 8.2Z" fill="${DIM}"/></marker></defs>
${o.join("\n")}
</svg>\n`;
}

// Shared parts of the drawings for forms C and D.
function frame(S, x0, cy, half, contour, right, bottom) {
  const X = (x) => x0 + x * S, Y = (y) => cy - y * S;
  const pts = [...contour, ...contour.slice(0, -1).reverse().map(([x, y]) => [x, -y])].map(([x, y]) => `${n(X(x))},${n(Y(y))}`).join(" ");
  const top = cy - half, h = 2 * half, w = right - x0;
  const o = [
    `<rect width="512" height="512" fill="#fff"/>`,
    `<rect x="${x0}" y="${top}" width="${w}" height="${h}" fill="#e9edf1"/><rect x="${x0}" y="${top}" width="${w}" height="${h}" fill="url(#h)"/>`,
    `<g stroke="${INK}" stroke-width="4" fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="M${right} ${top}H${x0}V${top + h}H${right}"/><polygon points="${pts}" fill="#fff"/></g>`,
    `<g stroke="${INK}" stroke-width="2" fill="none">${contour.slice(1, -1).map(([x, y]) => line(X(x), Y(y), X(x), Y(-y))).join("")}</g>`,
    `<g stroke="${INK}" stroke-width="1.6" stroke-dasharray="16 5 3 5">${line(12, cy, 506, cy)}</g>`,
  ];
  const d = [], labels = [];
  const thin = `stroke-width="1.4"`;
  return {
    X, Y, o, d, labels,
    // Diameter at depth `from`, dimensioned at xDim with its label beside the axis
    dia(v, xDim, from, name, lx = xDim, ly = cy + 40, anchor = "middle") {
      const side = xDim < X(from) ? -1 : 1;
      for (const s of [1, -1]) d.push(line(X(from) + 4 * side, Y((s * v) / 2), xDim + 8 * side, Y((s * v) / 2), thin));
      d.push(line(xDim, Y(v / 2), xDim, Y(-v / 2), arrows));
      labels.push(text(lx, ly, name, anchor));
    },
    // Depth from a to b, dimensioned at y
    depth(a, b, y, name, yFrom, small = false) {
      d.push(line(X(b), yFrom, X(b), y + 8, thin), line(X(a), top + h + 4, X(a), y + 8, thin), line(X(a), y, X(b), y, arrows));
      labels.push(small ? text(X(b) + 10, y + 10, name, "start") : text((X(a) + X(b)) / 2, y + 10, name));
    },
    leader(x, y, tx, ty, name, anchor = "middle") {
      d.push(line(X(x), Y(y), tx, ty, `marker-start="url(#a)"`));
      labels.push(text(tx, ty + (ty < Y(y) ? 0 : 22), name, anchor));
    },
    done(form) {
      o.push(`<g stroke="${DIM}" stroke-width="2.2" fill="none">${d.join("")}</g><g font-family="Arial, Helvetica, sans-serif" font-size="30" font-weight="700" fill="${DIM}">${labels.join("")}</g>`);
      return svg(form, o);
    },
  };
}

function drawC() {
  const d4 = 14, d5 = 16, t = 7.4;
  const b = ((d5 - d4) / 2) * r3, c = b + ((d2 - d1) / 2) * r3, tip = b + t - d1 / 2 / r3;
  const f = frame(20, 212, 216, 190, [[0, d5 / 2], [b, d4 / 2], [b, d2 / 2], [c, d1 / 2], [tip, d1 / 2], [b + t, 0]], 496);
  f.dia(d5, 44, 0, "d5"); f.dia(d4, 104, b, "d4"); f.dia(d2, 164, b, "d2");
  f.dia(d1, f.X(b + t) + 30, tip, "d1", f.X(b + t) + 40, 206, "start");
  f.depth(0, b, 440, "", f.Y(-d5 / 2)); f.labels.push(text(f.X(b / 2), 484, "b"));
  f.depth(b, b + t, 440, "", 222); f.labels.push(text(f.X(b + t / 2), 484, "t"));
  f.leader(b / 2, 7.5, 300, 58, "60°", "start");
  f.leader((b + c) / 2, 3.12, 340, 118, "60°", "start");
  f.leader(b + t - 0.55, -0.95, 410, 300, "120°");
  return f.done("C");
}

function drawD() {
  const m = 8, k = 6.8, c3 = 8.4, c4 = 12.2, t1 = 19, t2 = 25, t3 = 6;
  const t4 = ((c4 - c3) / 2) * r3, start = t3 + (c3 - k) / 2, tip = t2 + k / 2 / r3;
  const f = frame(11, 128, 150, 122, [[0, c4 / 2], [t4, c3 / 2], [t3, c3 / 2], [start, k / 2], [t2, k / 2], [tip, 0]], 500);
  const s0 = t3 + (c3 - m) / 2;
  f.o.push(`<g stroke="${INK}" stroke-width="2">${[1, -1].map((s) => line(f.X(s0), f.Y((s * m) / 2), f.X(t1), f.Y((s * m) / 2))).join("")}${line(f.X(t1), f.Y(m / 2), f.X(t1), f.Y(-m / 2), `stroke-width="4"`)}</g>`);
  f.dia(c4, 34, 0, "d4", 34, 196); f.dia(c3, 90, t4, "d3", 90, 196);
  f.dia(k, 448, t2, "d2", 458, 140, "start");
  f.leader(13, m / 2, 300, 62, "d1 (M8)");
  f.leader(t4 / 2, 5.15, 190, 62, "60°");
  f.leader(tip - 0.9, -1.56, 440, 226, "120°");
  f.depth(0, t4, 318, "t4", f.Y(-c3 / 2), true);
  f.depth(0, t3, 368, "t3", f.Y(-c3 / 2), true);
  f.depth(0, t1, 418, "t1", f.Y(-m / 2));
  f.depth(0, t2, 468, "t2", f.Y(-k / 2));
  return f.done("D");
}

const DRAWINGS = { a: () => draw("A"), b: () => draw("B"), c: drawC, d: drawD };
for (const [f, make] of Object.entries(DRAWINGS)) writeFileSync(new URL(`form-${f}.svg`, import.meta.url), make());
