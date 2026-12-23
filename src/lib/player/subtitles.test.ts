import assert from "node:assert/strict";
import { test } from "node:test";
import { OWN_STYLE, subtitleOptions } from "#lib/settings/subtitles.ts";
import { folderOf, ownFile, parseTrackList, samePath, timing } from "./tracks.ts";

const VIDEO = "C:\\Mova\\Movies\\Sintel (2010).mkv";
const file = (id: number, path: string, lang?: string) => ({ id, type: "sub", external: true, "external-filename": path, lang, codec: "subrip" });
const own = (...list: object[]) => ownFile(parseTrackList(list).subs, VIDEO, ["eng", "en"])?.id;

test("the subtitle file with the name of the video goes first", () => {
  const inside = { id: 1, type: "sub", lang: "eng", selected: true };
  assert.equal(own(inside, file(2, "C:/Mova/Movies/sintel (2010).en.srt", "en"), file(3, "C:/Mova/Movies/Sintel (2010).srt")), 3);
  // Next to the video before the owner's other folder.
  assert.equal(own(file(2, "D:\\Subs\\Sintel (2010).srt"), file(3, "C:\\Mova\\Movies\\Sintel (2010).srt")), 3);
  assert.equal(own(inside, file(2, "D:\\Subs\\Sintel (2010).srt")), 2);
});

test("without it, only a file in the owner's language", () => {
  assert.equal(own(file(1, "C:\\Mova\\Movies\\Sintel (2010).es.srt", "es"), file(2, "C:\\Mova\\Movies\\Sintel (2010).en.srt", "en")), 2);
  assert.equal(own(file(1, "C:\\Mova\\Movies\\Sintel (2010).es.srt", "es")), undefined);
  assert.equal(own(file(1, "C:\\Mova\\Movies\\Sintel (2010) making of.srt")), undefined);
  assert.equal(own({ id: 1, type: "sub", lang: "eng" }), undefined);
});

test("paths are compared as Windows does", () => {
  assert.ok(samePath("C:/Subs/A.srt", "c:\\subs\\a.srt"));
  assert.equal(folderOf("C:\\Subs\\a.srt"), "C:\\Subs");
});

test("timing is told in words", () => {
  assert.equal(timing(0), "As in the file");
  assert.equal(timing(0.30000000000000004), "0.3 s later");
  assert.equal(timing(-1), "1 s earlier");
});

test("the look of Mova, for mpv", () => {
  const options = subtitleOptions(OWN_STYLE);
  assert.equal(options["sub-font"], "Exo 2");
  // Letters 75% as tall as those mpv drew before, at 38 in Arial.
  assert.equal(options["sub-font-size"], "38.9");
  assert.equal(options["sub-color"], "#ffffffff");
  assert.equal(options["sub-margin-y"], "36");
  assert.equal(options["sub-ass-override"], "scale");
  assert.equal(subtitleOptions({ ...OWN_STYLE, font: "Arial", size: 100 })["sub-font-size"], "38");
});

test("a background takes the place of the shadow", () => {
  const shadow = subtitleOptions({ ...OWN_STYLE, shadow: 20, opacity: 50 });
  assert.equal(shadow["sub-border-style"], "outline-and-shadow");
  assert.equal(shadow["sub-shadow-offset"], "2");
  assert.equal(shadow["sub-outline-color"], "#80000000");
  const box = subtitleOptions({ ...OWN_STYLE, shadow: 20, background: 50, backgroundColor: "#203040" });
  assert.equal(box["sub-border-style"], "background-box");
  assert.equal(box["sub-back-color"], "#80203040");
});
