// Makes src-tauri/fonts from the Exo 2 of the interface: libmpv draws the
// subtitles, and it reads neither WOFF2 nor the weights of a variable font. Each
// file is unpacked and fixed at one weight. Run it again after updating
// @fontsource-variable/exo-2:
//
//   node scripts/subtitle-fonts.mjs
//
// Formats: https://www.w3.org/TR/WOFF2/ and the gvar, avar and glyf chapters of
// the OpenType specification.

import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { brotliDecompressSync } from "node:zlib";

const FROM = new URL("../node_modules/@fontsource-variable/exo-2/files/", import.meta.url);
const TO = new URL("../src-tauri/fonts/", import.meta.url);
/** Medium is the weight of the text in Mova. */
const WEIGHTS = { 500: "Medium", 700: "Bold" };

// The tables a WOFF2 file names by number, up to the last one used here.
const TAGS =
  "cmap head hhea hmtx maxp name OS/2 post cvt_ fpgm glyf loca prep CFF_ VORG EBDT EBLC gasp hdmx kern LTSH PCLT VDMX vhea vmtx BASE GDEF GPOS GSUB EBSC JSTF MATH CBDT CBLC COLR CPAL SVG_ sbix acnt avar bdat bloc bsln cvar fdsc feat fmtx fvar gvar"
    .split(" ")
    .map((tag) => tag.replace("_", " "));
/** What only a variable or a hinted font needs. */
const DROPPED = ["fvar", "gvar", "avar", "HVAR", "MVAR", "STAT", "prep", "gasp"];

class Reader {
  constructor(bytes, at = 0) {
    this.bytes = bytes;
    this.at = at;
  }
  u8 = () => this.bytes[this.at++];
  i8 = () => this.bytes.readInt8(this.at++);
  u16 = () => this.bytes.readUInt16BE((this.at += 2) - 2);
  i16 = () => this.bytes.readInt16BE((this.at += 2) - 2);
  u32 = () => this.bytes.readUInt32BE((this.at += 4) - 4);
  f2dot14 = () => this.i16() / 16384;
  take(length) {
    const part = this.bytes.subarray(this.at, (this.at += length));
    if (part.length !== length) throw new Error("The font ends too soon");
    return part;
  }
  /** UIntBase128 */
  base128() {
    let value = 0;
    for (let i = 0; i < 5; i++) {
      const byte = this.u8();
      value = value * 128 + (byte & 127);
      if (byte < 128) return value;
    }
    throw new Error("Not a WOFF2 number");
  }
  /** 255UInt16 */
  short() {
    const code = this.u8();
    if (code === 253) return this.u16();
    if (code === 254) return this.u8() + 506;
    if (code === 255) return this.u8() + 253;
    return code;
  }
}

const u16 = (...values) => {
  const bytes = Buffer.alloc(values.length * 2);
  values.forEach((value, i) => bytes.writeUInt16BE(value & 0xffff, i * 2));
  return bytes;
};
const padded = (bytes) => Buffer.concat([bytes, Buffer.alloc(-bytes.length & 3)]);

// ---- WOFF2 -------------------------------------------------------------------

function unpack(file) {
  const reader = new Reader(readFileSync(file));
  if (reader.take(4).toString() !== "wOF2") throw new Error(`Not a WOFF2 file: ${file}`);
  reader.at = 12;
  const count = reader.u16();
  reader.at = 20;
  const packedSize = reader.u32();
  reader.at = 48;
  const entries = [];
  for (let i = 0; i < count; i++) {
    const flags = reader.u8();
    const tag = (flags & 63) === 63 ? reader.take(4).toString() : TAGS[flags & 63];
    // glyf and loca say 0 when they are transformed; the others say 0 when they are not.
    const transformed = tag === "glyf" || tag === "loca" ? flags >> 6 === 0 : flags >> 6 !== 0;
    const size = reader.base128();
    entries.push({ tag, transformed, size: transformed ? reader.base128() : size });
  }
  const data = new Reader(brotliDecompressSync(reader.take(packedSize)));
  const tables = {};
  for (const { tag, transformed, size } of entries) {
    tables[tag] = Buffer.from(data.take(size));
    if (tag !== "hmtx" && transformed !== (tag === "glyf" || tag === "loca")) throw new Error(`Unexpected form of ${tag}`);
  }
  const glyphs = readGlyphs(tables.glyf);
  readWidths(tables, glyphs, entries.find(({ tag }) => tag === "hmtx").transformed);
  return { tables, glyphs };
}

/** The step to the next point of an outline, in one to five bytes. */
function readStep(flag, glyph) {
  const sign = (bits, value) => (bits & 1 ? value : -value);
  if (flag < 10) return [0, sign(flag, ((flag & 14) << 7) + glyph.u8())];
  if (flag < 20) return [sign(flag, (((flag - 10) & 14) << 7) + glyph.u8()), 0];
  if (flag < 84) {
    const high = flag - 20;
    const low = glyph.u8();
    return [sign(flag, 1 + (high & 48) + (low >> 4)), sign(flag >> 1, 1 + ((high & 12) << 2) + (low & 15))];
  }
  if (flag < 120) {
    const high = flag - 84;
    return [sign(flag, 1 + (Math.floor(high / 12) << 8) + glyph.u8()), sign(flag >> 1, 1 + (((high % 12) >> 2) << 8) + glyph.u8())];
  }
  if (flag < 124) {
    const [a, b, c] = glyph.take(3);
    return [sign(flag, (a << 4) + (b >> 4)), sign(flag >> 1, ((b & 15) << 8) + c)];
  }
  return [sign(flag, glyph.u16()), sign(flag >> 1, glyph.u16())];
}

/** Each glyph as `{ ends, points }` or `{ parts }`, or `{}` if it is blank. Leaves the hinting out. */
function readGlyphs(bytes) {
  const header = new Reader(bytes, 4);
  const count = header.u16();
  header.u16();
  const sizes = Array.from({ length: 7 }, () => header.u32());
  const [contours, perContour, flags, glyph, composite, , hints] = sizes.map((size) => new Reader(header.take(size)));
  return Array.from({ length: count }, () => {
    const outlines = contours.i16();
    if (outlines === 0) return {};
    if (outlines < 0) {
      const parts = [];
      let flag;
      let hinted = false;
      do {
        flag = composite.u16();
        const part = { flag, index: composite.u16() };
        if (!(flag & 2)) throw new Error("A part placed by points is not supported");
        [part.x, part.y] = flag & 1 ? [composite.i16(), composite.i16()] : [composite.i8(), composite.i8()];
        part.scale = composite.take(flag & 8 ? 2 : flag & 0x40 ? 4 : flag & 0x80 ? 8 : 0);
        hinted ||= Boolean(flag & 0x100);
        parts.push(part);
      } while (flag & 0x20);
      if (hinted) hints.take(glyph.short());
      return { parts };
    }
    const ends = [];
    let total = 0;
    for (let i = 0; i < outlines; i++) ends.push((total += perContour.short()) - 1);
    let x = 0;
    let y = 0;
    const points = Array.from({ length: total }, () => {
      const flag = flags.u8();
      const [dx, dy] = readStep(flag & 127, glyph);
      return { x: (x += dx), y: (y += dy), on: flag < 128 };
    });
    hints.take(glyph.short());
    return { ends, points };
  });
}

/** Adds the width of each glyph. The side bearings follow from the outlines. */
function readWidths({ hmtx, hhea }, glyphs, transformed) {
  const count = hhea.readUInt16BE(34);
  // Transformed, the widths are together after a byte of flags; else each one has its bearing.
  const [start, step] = transformed ? [1, 2] : [0, 4];
  glyphs.forEach((glyph, i) => (glyph.width = hmtx.readUInt16BE(start + Math.min(i, count - 1) * step)));
}

// ---- One weight of a variable font -------------------------------------------

/** Where a weight is between -1, 0 (the default) and 1. */
function position({ fvar, avar }, weight) {
  const axis = new Reader(fvar, fvar.readUInt16BE(4) + 4);
  const [min, normal, max] = [axis.u32(), axis.u32(), axis.u32()].map((v) => v / 65536);
  const at = weight < normal ? (weight - normal) / (normal - min) : (weight - normal) / (max - normal);
  const map = new Reader(avar, 8);
  const stops = Array.from({ length: map.u16() }, () => [map.f2dot14(), map.f2dot14()]);
  const next = stops.findIndex(([from]) => from >= at);
  if (next <= 0) return at;
  const [[x0, y0], [x1, y1]] = [stops[next - 1], stops[next]];
  return y0 + ((at - x0) / (x1 - x0)) * (y1 - y0);
}

function pointNumbers(reader) {
  let count = reader.u8();
  if (count === 0) return undefined;
  if (count & 128) count = ((count & 127) << 8) | reader.u8();
  const numbers = [];
  let last = 0;
  while (numbers.length < count) {
    const run = reader.u8();
    for (let i = 0; i <= (run & 127); i++) numbers.push((last += run & 128 ? reader.u16() : reader.u8()));
  }
  return numbers;
}

function deltas(reader, count) {
  const values = [];
  while (values.length < count) {
    const run = reader.u8();
    for (let i = 0; i <= (run & 63); i++) values.push(run & 128 ? 0 : run & 64 ? reader.i16() : reader.i8());
  }
  return values;
}

/** Moves the points a variation leaves out along with their neighbours. */
function fillIn(moves, points, ends) {
  let start = 0;
  for (const end of ends) {
    const known = [];
    for (let i = start; i <= end; i++) if (moves[i]) known.push(i);
    if (known.length > 0) {
      for (let k = 0; k < known.length; k++) {
        const a = known[k];
        const b = known[(k + 1) % known.length];
        for (let i = a === end ? start : a + 1; i !== b; i = i === end ? start : i + 1) {
          moves[i] = ["x", "y"].map((axis, n) => {
            const [low, high] = points[a][axis] <= points[b][axis] ? [a, b] : [b, a];
            const [from, to, here] = [points[low][axis], points[high][axis], points[i][axis]];
            if (from === to) return moves[a][n] === moves[b][n] ? moves[a][n] : 0;
            if (here <= from) return moves[low][n];
            if (here >= to) return moves[high][n];
            return moves[low][n] + ((here - from) / (to - from)) * (moves[high][n] - moves[low][n]);
          });
        }
      }
    }
    start = end + 1;
  }
}

/** Puts every glyph at one place of the weight axis. */
function instance(gvar, glyphs, at) {
  const header = new Reader(gvar, 6);
  const sharedCount = header.u16();
  const shared = new Reader(gvar, header.u32());
  const peaks = Array.from({ length: sharedCount }, () => shared.f2dot14());
  header.u16();
  const long = header.u16() & 1;
  const start = header.u32();
  const offsets = Array.from({ length: glyphs.length + 1 }, () => (long ? header.u32() : header.u16() * 2));

  return glyphs.map((glyph, g) => {
    const places = glyph.points ?? glyph.parts ?? [];
    // Four more points stand for the edges of the glyph; the first two give its width.
    const count = places.length + 4;
    const total = Array.from({ length: count }, () => [0, 0]);
    if (offsets[g + 1] > offsets[g]) {
      const reader = new Reader(gvar, start + offsets[g]);
      const flags = reader.u16();
      const data = new Reader(gvar, start + offsets[g] + reader.u16());
      const everyone = flags & 0x8000 ? pointNumbers(data) : undefined;
      for (let i = 0; i < (flags & 0xfff); i++) {
        const size = reader.u16();
        const index = reader.u16();
        const peak = index & 0x8000 ? reader.f2dot14() : peaks[index & 0xfff];
        const [from, to] = index & 0x4000 ? [reader.f2dot14(), reader.f2dot14()] : [Math.min(peak, 0), Math.max(peak, 0)];
        const own = new Reader(gvar, data.at);
        data.at += size;
        const share = peak === 0 || at === peak ? 1 : at <= from || at >= to ? 0 : at < peak ? (at - from) / (peak - from) : (to - at) / (to - peak);
        if (share === 0) continue;
        const numbers = index & 0x2000 ? pointNumbers(own) : everyone;
        const xs = deltas(own, numbers?.length ?? count);
        const ys = deltas(own, numbers?.length ?? count);
        const moves = new Array(count);
        xs.forEach((x, n) => (moves[numbers?.[n] ?? n] = [x, ys[n]]));
        if (glyph.points) fillIn(moves, glyph.points, glyph.ends);
        moves.forEach((move, n) => {
          total[n][0] += move[0] * share;
          total[n][1] += move[1] * share;
        });
      }
    }
    const left = total[places.length][0];
    const moved = places.map((place, i) => ({ ...place, x: Math.round(place.x + total[i][0] - (glyph.points ? left : 0)), y: Math.round(place.y + total[i][1]) }));
    const width = Math.round(glyph.width + total[places.length + 1][0] - left);
    return glyph.points ? { ends: glyph.ends, points: moved, width } : glyph.parts ? { parts: moved, width } : { width };
  });
}

// ---- TrueType ----------------------------------------------------------------

/** The points of a glyph, with those of its parts. */
function outline(glyphs, glyph) {
  if (!glyph.parts) return glyph.points ?? [];
  return glyph.parts.flatMap(({ flag, index, x, y, scale }) => {
    const s = new Reader(scale);
    const [a, b, c, d] = flag & 8 ? [s.f2dot14(), 0, 0, scale.readInt16BE(0) / 16384] : flag & 0x40 ? [s.f2dot14(), 0, 0, s.f2dot14()] : flag & 0x80 ? [s.f2dot14(), s.f2dot14(), s.f2dot14(), s.f2dot14()] : [1, 0, 0, 1];
    return outline(glyphs, glyphs[index]).map((p) => ({ x: Math.round(p.x * a + p.y * c + x), y: Math.round(p.x * b + p.y * d + y) }));
  });
}

function box(points) {
  const xs = points.map((p) => p.x);
  const ys = points.map((p) => p.y);
  return points.length === 0 ? [0, 0, 0, 0] : [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
}

function writeGlyph(glyph, bounds) {
  if (glyph.parts) {
    const parts = glyph.parts.map(({ flag, index, x, y, scale }) => Buffer.concat([u16((flag | 1) & ~0x100, index, x, y), scale]));
    return Buffer.concat([u16(-1, ...bounds), ...parts]);
  }
  if (!glyph.points) return Buffer.alloc(0);
  // Two bytes for every step: plain, and small enough.
  const steps = (axis) => u16(...glyph.points.map((p, i) => p[axis] - (glyph.points[i - 1]?.[axis] ?? 0)));
  // The first point also says that contours may overlap.
  const flags = Buffer.from(glyph.points.map((p, i) => (p.on ? 1 : 0) | (i === 0 ? 0x40 : 0)));
  return Buffer.concat([u16(glyph.ends.length, ...bounds, ...glyph.ends, 0), flags, steps("x"), steps("y")]);
}

function names(old, style, italic) {
  const reader = new Reader(old, 2);
  const count = reader.u16();
  const strings = reader.u16();
  const kept = new Map();
  for (let i = 0; i < count; i++) {
    const [platform, , , id, length, offset] = Array.from({ length: 6 }, () => reader.u16());
    if (platform === 3) kept.set(id, Buffer.from(old.subarray(strings + offset, strings + offset + length)).swap16().toString("utf16le"));
  }
  const full = `${style}${italic ? " Italic" : ""}`;
  const texts = { 0: kept.get(0), 1: kept.get(1), 2: full, 4: `${kept.get(1)} ${full}`, 5: kept.get(5), 6: `Exo2-${full.replace(" ", "")}`, 13: kept.get(13), 14: kept.get(14) };
  const records = Object.entries(texts).filter(([, text]) => text);
  const bodies = records.map(([, text]) => Buffer.from(text, "utf16le").swap16());
  let offset = 0;
  const rows = records.map(([id], i) => u16(3, 1, 0x409, Number(id), bodies[i].length, (offset += bodies[i].length) - bodies[i].length));
  return Buffer.concat([u16(0, records.length, 6 + 12 * records.length), ...rows, ...bodies]);
}

function checksum(bytes) {
  let sum = 0;
  for (let i = 0; i < bytes.length; i += 4) sum = (sum + bytes.readUInt32BE(i)) >>> 0;
  return sum;
}

function pack(tables) {
  const tags = Object.keys(tables).sort();
  const power = Math.floor(Math.log2(tags.length));
  const directory = [Buffer.from([0, 1, 0, 0]), u16(tags.length, 16 << power, power, 16 * tags.length - (16 << power))];
  tables.head.writeUInt32BE(0, 8);
  let offset = 12 + 16 * tags.length;
  let head = 0;
  for (const tag of tags) {
    const entry = Buffer.alloc(16);
    entry.write(tag, "latin1");
    entry.writeUInt32BE(checksum(padded(tables[tag])), 4);
    entry.writeUInt32BE(offset, 8);
    entry.writeUInt32BE(tables[tag].length, 12);
    directory.push(entry);
    if (tag === "head") head = offset;
    offset += padded(tables[tag]).length;
  }
  const font = Buffer.concat([...directory, ...tags.map((tag) => padded(tables[tag]))]);
  font.writeUInt32BE((0xb1b0afba - checksum(font)) >>> 0, head + 8);
  return font;
}

function fixedAt({ tables, glyphs }, weight, italic) {
  const fixed = instance(tables.gvar, glyphs, position(tables, weight));
  const out = Object.fromEntries(Object.entries(tables).map(([tag, bytes]) => [tag, Buffer.from(bytes)]));
  for (const tag of DROPPED) delete out[tag];

  const boxes = fixed.map((glyph) => box(outline(fixed, glyph)));
  const outlines = fixed.map((glyph, i) => padded(writeGlyph(glyph, boxes[i])));
  out.glyf = Buffer.concat(outlines);
  out.loca = Buffer.alloc((fixed.length + 1) * 4);
  let offset = 0;
  outlines.forEach((bytes, i) => out.loca.writeUInt32BE((offset += bytes.length), (i + 1) * 4));
  out.hmtx = u16(...fixed.flatMap((glyph, i) => [glyph.width, boxes[i][0]]));
  out.hhea.writeUInt16BE(fixed.length, 34);
  out.hhea.writeUInt16BE(Math.max(...fixed.map((glyph) => glyph.width)), 10);

  const bold = weight >= 700;
  out.head.writeInt16BE(1, 50); // the long form of loca
  out.head.writeUInt16BE((bold ? 1 : 0) | (italic ? 2 : 0), 44);
  out["OS/2"].writeUInt16BE(weight, 4);
  // Italic, bold or regular; the rest of the flags stay.
  out["OS/2"].writeUInt16BE((out["OS/2"].readUInt16BE(62) & ~0x61) | (italic ? 1 : 0) | (bold ? 0x20 : 0) | (!bold && !italic ? 0x40 : 0), 62);
  out.name = names(tables.name, WEIGHTS[weight], italic);
  return pack(out);
}

mkdirSync(TO, { recursive: true });
for (const file of readdirSync(FROM)) {
  const [, script, slant] = /^exo-2-(.+)-wght-(normal|italic)\.woff2$/.exec(file);
  const font = unpack(new URL(file, FROM));
  for (const [weight, style] of Object.entries(WEIGHTS)) {
    const italic = slant === "italic";
    writeFileSync(new URL(`exo-2-${script}-${style.toLowerCase()}${italic ? "-italic" : ""}.ttf`, TO), fixedAt(font, Number(weight), italic));
  }
}
