// How subtitles look: the choices in Settings, and what they are for mpv and for
// the preview. mpv measures in lines of a picture 720 lines high.

import type { SubtitleStyle } from "#lib/api/settings.ts";

/** The font of Mova. mpv reads it from src-tauri/fonts. */
const OWN_FONT = "Exo 2";
/** The same as in src-tauri/src/settings.rs. */
export const OWN_STYLE: SubtitleStyle = {
  font: OWN_FONT,
  size: 75,
  bold: false,
  italic: false,
  color: "#ffffff",
  opacity: 100,
  outline: 16,
  outlineColor: "#000000",
  shadow: 0,
  background: 0,
  backgroundColor: "#000000",
  atTop: false,
  distance: 5,
  align: "center",
  letterSpacing: 0,
  lineSpacing: 0,
  blackBars: true,
  restyle: false,
};

/** Besides Mova's, the ones every Windows 11 has. */
export const FONTS = [OWN_FONT, "Arial", "Bahnschrift", "Calibri", "Cambria", "Comic Sans MS", "Consolas", "Georgia", "Segoe UI", "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana"];
export const SIZES = [50, 60, 75, 90, 100, 115, 130, 150, 200];

/** What mpv would use: 100%. */
const FULL_SIZE = 38;
/** mpv counts the room above and below the letters, and Exo 2 has more than most: this makes its letters as tall as Arial's. */
const OWN_FONT_SCALE = 1.364;
/** Around the text, in its box. */
const BOX_PADDING = 5;

const fontSize = ({ font, size }: SubtitleStyle) => Math.round(FULL_SIZE * (size / 100) * (font === OWN_FONT ? OWN_FONT_SCALE : 1) * 10) / 10;

/** "#aarrggbb", as mpv wants it. */
const color = (rgb: string, opacity: number) =>
  `#${Math.round((opacity / 100) * 255)
    .toString(16)
    .padStart(2, "0")}${rgb.slice(1)}`;

export function subtitleOptions(style: SubtitleStyle): Record<string, string> {
  const boxed = style.background > 0;
  const options = {
    "sub-font": style.font,
    "sub-font-size": fontSize(style),
    "sub-bold": style.bold ? "yes" : "no",
    "sub-italic": style.italic ? "yes" : "no",
    "sub-color": color(style.color, style.opacity),
    "sub-outline-color": color(style.outlineColor, style.opacity),
    "sub-outline-size": style.outline / 10,
    // With a box, mpv takes the color and the size of the shadow for it.
    "sub-border-style": boxed ? "background-box" : "outline-and-shadow",
    "sub-back-color": boxed ? color(style.backgroundColor, style.background) : color("#000000", style.opacity * 0.75),
    "sub-shadow-offset": boxed ? BOX_PADDING : style.shadow / 10,
    "sub-spacing": style.letterSpacing / 10,
    "sub-line-spacing": style.lineSpacing / 10,
    "sub-align-x": style.align,
    "sub-align-y": style.atTop ? "top" : "bottom",
    "sub-margin-y": Math.round((720 * style.distance) / 100),
    "sub-use-margins": style.blackBars ? "yes" : "no",
    "sub-ass-override": style.restyle ? "force" : "scale",
  };
  return Object.fromEntries(Object.entries(options).map(([name, value]) => [name, String(value)]));
}

/** Height of a line of a font, for its size in CSS. mpv's size is this height, not that size. */
function lineOf(font: string): number {
  if (font === OWN_FONT) return 1.469;
  const context = document.createElement("canvas").getContext("2d");
  if (!context) return 1.2;
  context.font = `100px "${font}"`;
  const { fontBoundingBoxAscent, fontBoundingBoxDescent } = context.measureText("H");
  return (fontBoundingBoxAscent + fontBoundingBoxDescent) / 100;
}

/** The same look in CSS, as big as on a picture 1080 lines high. */
export function previewCss(style: SubtitleStyle): string {
  const px = (lines: number) => `${(lines * 1.5).toFixed(2)}px`;
  const faded = (rgb: string, opacity: number) => `color-mix(in srgb, ${rgb} ${opacity}%, transparent)`;
  const line = fontSize(style);
  const boxed = style.background > 0;
  const css = {
    "font-family": style.font === OWN_FONT ? '"Exo 2 Variable"' : `"${style.font}"`,
    "font-size": px(line / lineOf(style.font)),
    "line-height": px(line + style.lineSpacing / 10),
    "font-weight": style.bold ? 700 : style.font === OWN_FONT ? 500 : 400,
    "font-style": style.italic ? "italic" : "normal",
    "letter-spacing": px(style.letterSpacing / 10),
    "text-align": style.align,
    color: faded(style.color, style.opacity),
    // Half of it is behind the letters.
    "-webkit-text-stroke": `${px(style.outline / 5)} ${faded(style.outlineColor, style.opacity)}`,
    "text-shadow": !boxed && style.shadow > 0 ? `${px(style.shadow / 10)} ${px(style.shadow / 10)} 0 ${faded("#000000", style.opacity * 0.75)}` : "none",
    background: boxed ? faded(style.backgroundColor, style.background) : "none",
    padding: boxed ? px(BOX_PADDING) : "0",
  };
  return Object.entries(css)
    .map(([name, value]) => `${name}: ${value}`)
    .join("; ");
}
