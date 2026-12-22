import { redirect } from "@sveltejs/kit";
import { getSettings } from "#lib/api/settings.ts";

/** The library has nothing to show until the first run is done. */
export async function load() {
  const settings = await getSettings();
  if (!settings.movaFolder || !(settings.hasTmdbKey || settings.tmdbSkipped)) redirect(307, "/welcome");
}
