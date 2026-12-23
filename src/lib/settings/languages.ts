// The languages offered for audio and subtitles. Files name them with two or
// three letters, and some have two codes of three.

const CODES = [
  ["eng", "en"],
  ["spa", "es"],
  ["cat", "ca"],
  ["fre", "fra", "fr"],
  ["ger", "deu", "de"],
  ["ita", "it"],
  ["por", "pt"],
  ["dut", "nld", "nl"],
  ["swe", "sv"],
  ["pol", "pl"],
  ["rus", "ru"],
  ["tur", "tr"],
  ["ara", "ar"],
  ["hin", "hi"],
  ["jpn", "ja"],
  ["kor", "ko"],
  ["chi", "zho", "zh"],
];

const names = new Intl.DisplayNames(["en"], { type: "language" });

export const LANGUAGES = CODES.map((codes) => ({ value: codes[0], text: names.of(codes[codes.length - 1]) ?? codes[0] }));

export const AS_IN_VIDEO = { value: "", text: "As in the video" };

/** For mpv: every code of the language, "fre,fra,fr". */
export const allCodes = (code: string) => (CODES.find((codes) => codes[0] === code) ?? [code]).join(",");
