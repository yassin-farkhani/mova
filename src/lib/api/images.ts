import { convertFileSrc } from "@tauri-apps/api/core";

/** The address of a cached image, through the asset protocol. */
export const imageUrl = (path: string | null | undefined): string | undefined => (path ? convertFileSrc(path) : undefined);
