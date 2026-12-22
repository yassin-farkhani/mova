import { getSettings } from "#lib/api/settings.ts";

export const load = async () => ({ settings: await getSettings() });
