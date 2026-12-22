import { test } from "node:test";
import assert from "node:assert/strict";
import type { Episode, Library, Movie, MovieEntry, Progress, Show, Track, VideoFile } from "#lib/api/library.ts";
import type { ReviewItem } from "#lib/api/review.ts";
import { audioFacts, episodeCode, formatLength, formatSize, movieLabel, sagaLabel, showLabel, showMeta, subtitleFacts, videoFacts, videoQuality, yearSpan } from "./describe.ts";
import { arrangeMovies, filterCount, following, MOVIE_FILTERS, newSince } from "./movies.ts";
import { arrangeShows, newEpisodes, seasonCount, showShare } from "./shows.ts";
import { groupHits, moveInResults } from "./search.ts";
import { searchName, seasonChoices, suggestNumbers } from "./review.ts";
import { videoAfter, videoAt } from "./videos.ts";
import { parseTrackList, sameTrack } from "#lib/player/tracks.ts";
import { inProgress, nextEpisode, nextMovie, resumePoint, watchedShare } from "./watching.ts";

const DAY = 24 * 60 * 60;
const NOW = 1000 * DAY;

const at = (position: number, updatedAt = 1): Progress => ({ position, duration: 6000, watched: false, updatedAt });
const seen = (updatedAt = 1): Progress => ({ position: 5990, duration: 6000, watched: true, updatedAt });
const file = (progress: Progress | null = null): VideoFile => ({ path: "x.mkv", size: 1, duration: 6000, progress });

function movie(title: string, year: number | null = 2012, more: Partial<Movie> = {}): Movie {
  return {
    key: `Movies/${title}`,
    folderName: title,
    title: { value: title, source: "folder" },
    originalTitle: null,
    year: { value: year, source: "folder" },
    overview: { value: null, source: "folder" },
    genres: [],
    rating: null,
    poster: null,
    backdrop: null,
    tmdbId: null,
    matchState: null,
    artEdited: false,
    addedAt: NOW - 100 * DAY,
    removedAt: null,
    runtime: null,
    file: file(),
    ...more,
  };
}
const single = (...args: Parameters<typeof movie>): MovieEntry => ({ kind: "movie", ...movie(...args) });
const saga = (title: string, movies: Movie[]): MovieEntry & { kind: "saga" } => ({ ...movie(title, movies[0].year.value), kind: "saga", movies, customOrder: false });

function show(title: string, seasons: (Progress | null)[][]): Show {
  const episode = (progress: Progress | null, number: number): Episode => ({
    key: `${title}/${number}`,
    folderName: "",
    number,
    numberEnd: null,
    fileNumber: number,
    numberEdited: false,
    title: { value: `Episode ${number}`, source: "folder" },
    overview: { value: null, source: "folder" },
    airDate: null,
    runtime: null,
    still: null,
    addedAt: NOW - 100 * DAY,
    file: file(progress),
  });
  return {
    ...movie(title),
    endYear: null,
    miniseries: false,
    loose: [],
    placed: [],
    excluded: [],
    tmdbSeasons: [],
    seasons: seasons.map((episodes, i) => ({
      number: i + 1,
      title: { value: `Season ${i + 1}`, source: "folder" },
      keys: [],
      poster: null,
      tmdbEpisodes: null,
      episodes: episodes.map((progress, e) => episode(progress, e + 1)),
    })),
  };
}
const titles = (entries: { title: { value: string } }[]) => entries.map((e) => e.title.value).join(", ");

test("lengths and year spans read as in the design", () => {
  assert.equal(formatLength(12 * 60), "12 min");
  assert.equal(formatLength(102 * 60), "1 h 42 min");
  assert.equal(formatLength(120 * 60), "2 h");
  assert.equal(formatLength(5), "1 min");
  assert.equal(yearSpan([2016, null, 2013]), "2013–2016");
  assert.equal(yearSpan([2013, 2013]), "2013");
  assert.equal(yearSpan([null]), undefined);
});

test("video quality looks at both sides of the picture", () => {
  const video = (width: number, height: number, codec: string) => [{ kind: "video", width, height, codec } as Track];
  assert.equal(videoQuality(video(3840, 1714, "hevc")), "4K HEVC");
  assert.equal(videoQuality(video(1916, 1078, "h264")), "1080p H.264");
  assert.equal(videoQuality(video(1440, 1080, "h264")), "1080p H.264");
  assert.equal(videoQuality(video(720, 576, "mpeg2video")), "SD MPEG-2");
  assert.equal(videoQuality([]), undefined);
});

test("the cards of a movie page name what is in the file", () => {
  const track = (kind: Track["kind"], more: Partial<Track>): Track => ({
    kind,
    codec: null,
    language: null,
    title: null,
    channels: null,
    width: null,
    height: null,
    fps: null,
    profile: null,
    default: false,
    forced: false,
    externalPath: null,
    ...more,
  });
  const tracks = [
    track("video", { width: 3840, height: 1714, codec: "hevc", profile: "Main 10", fps: 23.976 }),
    track("audio", { language: "eng", title: "Commentary", channels: 2 }),
    track("audio", { language: "eng", codec: "ac3", channels: 6, default: true }),
    track("audio", { language: "spa", channels: 2 }),
    track("subtitle", { language: "eng" }),
    track("subtitle", { language: "eng", title: "SDH" }),
    track("subtitle", { language: "spa", externalPath: "Movies/A/A.es.srt" }),
  ];
  assert.deepEqual(videoFacts(tracks), { main: "3840 × 1714 · HEVC 10-bit", more: "23.98 fps" });
  assert.equal(videoFacts([track("video", { fps: 25.0001 })]).more, "25 fps");
  assert.deepEqual(audioFacts(tracks), { main: "English · AC3 5.1", more: "Commentary · Spanish Stereo" });
  assert.deepEqual(subtitleFacts(tracks), { main: "English · English (SDH)", more: "Spanish · from .srt next to the file" });
  assert.deepEqual(subtitleFacts([]), { main: "None", more: undefined });
  assert.equal(formatSize(6.3 * 1024 ** 3), "6.3 GB");
  assert.equal(formatSize(700 * 1024 ** 2), "700 MB");
});

test("a video resumes only when it is halfway", () => {
  assert.equal(resumePoint(file()), undefined);
  assert.equal(resumePoint(file(seen())), undefined);
  assert.equal(resumePoint(file(at(600))), 600);
  assert.equal(watchedShare(file(at(600))), 10);
});

test("labels name what Enter goes on with", () => {
  const halfway = movie("Tears of Steel", 2012, { genres: ["Science fiction", "Drama"], file: file(at(247)) });
  assert.deepEqual(movieLabel(halfway, "4K HEVC"), {
    facts: "2012 · Science fiction · 1 h 40 min · 4K HEVC",
    next: "Resume from 4:07",
    left: "1 h 36 min left",
  });
  assert.equal(movieLabel(movie("Mystery", null, { file: null })).facts, "Mystery");
  const trilogy = saga("Caminandes", [movie("One", 2013, { file: file(seen()) }), movie("Two", 2014), movie("Three", 2016)]);
  assert.deepEqual(sagaLabel(trilogy), { facts: "3 movies · 2013–2016 · 5 h", next: "Next: Two" });
});

test("the next one follows the last one played", () => {
  assert.equal(nextMovie([movie("One"), movie("Two")]), undefined);
  // Watched again from the start: goes on after the last played, not after the furthest.
  const again = show("Night Harbor", [[seen(5), null], [seen(2), null]]);
  assert.equal(nextEpisode(again)?.season.number, 1);
  assert.equal(nextEpisode(again)?.episode.number, 2);
  const across = nextEpisode(show("Signal", [[seen(1), seen(2)], [null]]));
  assert.equal(across?.season.number, 2);
  assert.equal(nextEpisode(show("Done", [[seen(1), seen(2)]])), undefined);
  assert.equal(nextEpisode(show("Halfway", [[seen(1), at(60, 2), null]]))?.episode.number, 2);
});

test("a show counts its seasons and names the next episode", () => {
  const watching = show("Harbor", [[seen(1), at(1500, 2)], [null, null]]);
  watching.seasons.push({ ...watching.seasons[1], number: 0, title: { value: "Specials", source: "folder" } });
  assert.equal(showMeta(watching), "2 seasons");
  assert.equal(showMeta({ ...watching, seasons: [...watching.seasons, { ...watching.seasons[1], number: null }] }), "2 seasons");
  assert.equal(showMeta({ ...show("Field", [[null]]), miniseries: true }), "Miniseries");
  assert.deepEqual(showLabel(watching), { facts: "2012 · 2 seasons · 4 episodes", next: "Next: S1 E2 “Episode 2”", left: "1 h 15 min left" });
  // One and a quarter of four; the specials do not count.
  assert.equal(showShare(watching), 31.25);
  assert.equal(showShare(show("New", [[null]])), undefined);
  assert.equal(seasonCount(watching.seasons[0]), "1 of 2");
  assert.equal(seasonCount(watching.seasons[1]), "2");
  const special = watching.seasons[2].episodes[0];
  assert.equal(episodeCode(watching.seasons[2], special), "Special 1");
  assert.equal(episodeCode(watching.seasons[0], { ...special, numberEnd: 2 }), "S1 E1–2");
  assert.equal(episodeCode(undefined, { ...special, number: null }), undefined);
});

test("shows filter by what is being watched and move up with new episodes", () => {
  const watching = show("A", [[seen(1), null]]);
  const done = show("B", [[seen(1)]]);
  const fresh = show("C", [[null, null]]);
  fresh.seasons[0].episodes[1].addedAt = NOW - DAY;
  const shows = [watching, done, fresh];
  assert.equal(titles(arrangeShows(shows, "watching", "title")), "A");
  assert.equal(titles(arrangeShows(shows, "unwatched", "title")), "C");
  assert.equal(titles(arrangeShows(shows, "all", "recent")), "C, A, B");
  assert.equal(newEpisodes(fresh, NOW - 2 * DAY), 1);
  assert.equal(newEpisodes(watching, NOW - 2 * DAY), 0);
});

test("review suggests free episode numbers, seasons and a name to search for", () => {
  const harbor = show("Harbor", [[null, null, null, null], [null]]);
  const [, , fog, pier] = harbor.seasons[0].episodes;
  harbor.seasons[0].episodes[1].number = 3;
  fog.number = pier.number = null;
  const files = [fog, pier].map((e) => ({ key: e.key, name: e.key }));
  const item: ReviewItem = { kind: "episodes", key: harbor.key, folder: "", title: "harbor.2012", reason: { kind: "noEpisodeNumber" }, candidates: [], files };
  assert.deepEqual(Object.values(suggestNumbers(harbor, item)), ["2", "4"]);
  assert.deepEqual(seasonChoices(harbor), [1, 2, 3]);
  assert.deepEqual(seasonChoices({ ...harbor, tmdbSeasons: [{ number: 5, episodes: 1 }] }), [1, 2, 3, 4, 5]);
  assert.equal(searchName({ movies: [], shows: [harbor] }, item), "Harbor");
});

test("search results go in groups and keep their order", () => {
  const harbor = show("Harbor", [[null, null]]);
  const episode = harbor.seasons[0].episodes[1];
  const hit = (key: string, kind: "movie" | "saga" | "show" | "episode") => ({ key, kind, title: [], quote: null });
  const found = groupHits({ movies: [], shows: [harbor] }, [hit(episode.key, "episode"), hit(harbor.key, "show"), hit("Movies/Gone", "movie")]);
  assert.deepEqual(found.shows.map((s) => s.show.key), [harbor.key]);
  assert.deepEqual(found.episodes.map((e) => e.episode.key), [episode.key]);
  assert.equal(found.movies.length, 0);
});

test("arrows go through a row of tiles, then episodes two by two", () => {
  // Three tiles (0 to 2) and three episodes (3 and 4, then 5).
  const go = (at: number, key: string) => moveInResults(at, 3, 6, `Arrow${key}`);
  assert.deepEqual([go(0, "Left"), go(0, "Right"), go(2, "Right"), go(1, "Up"), go(1, "Down")], [0, 1, 2, -1, 3]);
  assert.deepEqual([go(3, "Right"), go(4, "Right"), go(4, "Left"), go(3, "Down"), go(4, "Down")], [4, 4, 3, 5, 5]);
  assert.deepEqual([go(5, "Down"), go(5, "Right"), go(5, "Up"), go(3, "Up")], [5, 5, 3, 0]);
  assert.equal(moveInResults(1, 0, 2, "ArrowUp"), -1);
});

test("in progress lists halfway movies, also in sagas, and started shows", () => {
  const library: Library = {
    movies: [
      single("Spring", 2019, { file: file(at(60, 10)) }),
      single("Hero", 2018, { file: file(seen(50)) }),
      saga("Caminandes", [movie("One", 2013, { file: file(at(60, 30)) }), movie("Two", 2014)]),
    ],
    shows: [show("Night Harbor", [[seen(20), null]]), show("Signal", [[null]])],
  };
  assert.deepEqual(inProgress(library).map((i) => i.title), ["One", "Night Harbor", "Spring"]);
});

test("the first scan is not news, later arrivals are until they are started", () => {
  const added = (days: number, progress: Progress | null = null) => ({ addedAt: NOW - days * DAY, file: file(progress) });
  const fresh: Library = { movies: [single("A", 2000, added(1)), single("B", 2000, added(1))], shows: [] };
  assert.equal(filterCount(fresh.movies, "new", newSince(fresh, NOW)), 0);

  const grown: Library = {
    movies: [single("Old", 2000, added(90)), single("Weeks ago", 2000, added(20)), single("Yesterday", 2000, added(1)), single("Started", 2000, added(1, at(60)))],
    shows: [],
  };
  const since = newSince(grown, NOW);
  assert.equal(titles(arrangeMovies(grown.movies, "new", "title", since)), "Yesterday");
});

test("filters count movies, and a saga stays while one of its movies fits", () => {
  const trilogy = saga("Caminandes", [movie("One", 2013, { file: file(seen()) }), movie("Two", 2014), movie("Three", 2016)]);
  const movies = [single("Big Buck Bunny", 2008, { file: file(seen()) }), trilogy];
  assert.equal(filterCount(movies, "all", 0), 4);
  assert.equal(filterCount(movies, "unwatched", 0), 2);
  assert.equal(filterCount(movies, "sagas", 0), 1);
  assert.equal(titles(arrangeMovies(movies, "unwatched", "title", 0)), "Caminandes");
});

test("orders fall back to the title order and use a saga's newest movie", () => {
  const trilogy = saga("Caminandes", [movie("One", 2013), movie("Two", 2014, { addedAt: NOW })]);
  const movies = [single("Agent 327", 2017), single("Big Buck Bunny", 2008), trilogy];
  assert.equal(titles(arrangeMovies(movies, "all", "recent", 0)), "Caminandes, Agent 327, Big Buck Bunny");
  assert.equal(titles(arrangeMovies(movies, "all", "year", 0)), "Agent 327, Caminandes, Big Buck Bunny");
  assert.equal(titles(movies), "Agent 327, Big Buck Bunny, Caminandes");
});

test("F and the menu step through the filters and wrap around", () => {
  assert.equal(following(MOVIE_FILTERS, "all").id, "new");
  assert.equal(following(MOVIE_FILTERS, "sagas").id, "all");
  assert.equal(following(MOVIE_FILTERS, "all", -1).id, "sagas");
});

test("the player knows a video by its file and what comes after it", () => {
  const named = (path: string): VideoFile => ({ ...file(), path });
  const night = show("Night Harbor", [[null, null], [null], [null]]);
  night.seasons[0].number = 0;
  night.seasons[1].number = 1;
  night.seasons[2].number = 2;
  night.seasons.forEach((season, s) => season.episodes.forEach((episode, e) => (episode.file = named(`s${s}e${e + 1}`))));
  const first = movie("Dune", 2021, { file: named("dune1") });
  const second = movie("Dune: Part Two", 2024, { file: named("dune2") });
  const all: Library = { movies: [single("Drive", 2011, { file: named("drive") }), saga("Dune", [first, movie("Lost", 2022, { file: null }), second])], shows: [night] };

  assert.deepEqual(videoAt(all, "s2e1"), { path: "s2e1", title: "Episode 1", meta: "Night Harbor · S2 E1", owner: night.key });
  assert.equal(videoAt(all, "drive")?.meta, "2011 · 1 h 40 min");
  assert.equal(videoAt(all, "gone"), undefined);

  const after = (path: string) => videoAfter(all, path)?.path;
  assert.equal(after("s1e1"), "s2e1");
  assert.equal(after("s2e1"), undefined);
  assert.equal(after("s0e1"), "s0e2");
  assert.equal(after("s0e2"), undefined);
  assert.equal(after("dune1"), "dune2");
  assert.equal(after("dune2"), undefined);
  assert.equal(after("drive"), undefined);
});

test("what the owner takes off Continue comes back when it is played again", () => {
  const all = (removedAt: number | null): Library => ({ movies: [single("Drive", 2011, { file: file(at(100, 50)), removedAt })], shows: [] });
  assert.equal(inProgress(all(null)).length, 1);
  assert.equal(inProgress(all(60)).length, 0);
  assert.equal(inProgress(all(40)).length, 1);
});

test("a chosen track is found again in the next episode", () => {
  const list = (...tracks: { id: number; lang?: string; title?: string }[]) => parseTrackList(tracks.map((t) => ({ type: "audio", ...t }))).audio;
  const [, commentary] = list({ id: 1, lang: "eng" }, { id: 2, lang: "eng", title: "Commentary" });
  assert.equal(sameTrack(list({ id: 1, lang: "eng", title: "Commentary" }, { id: 2, lang: "eng" }), commentary.key)?.id, 1);
  assert.equal(sameTrack(list({ id: 1, lang: "jpn" }, { id: 2, lang: "eng" }), commentary.key)?.id, 2);
  assert.equal(sameTrack(list({ id: 1, lang: "jpn" }), commentary.key), undefined);
  const [plain] = list({ id: 3 });
  assert.equal(sameTrack(list({ id: 1 }, { id: 3 }), plain.key)?.id, 3);
});
