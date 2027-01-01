// Turns any picture the browser can read into a JPEG of the size Mova shows.

const SIZES = { poster: [400, 600], backdrop: [1280, 720] } as const;
const QUALITY = 0.9;

/** The middle of a picture that has the shape of `to`, and how large to keep it: never larger than it was. */
export function crop(width: number, height: number, [toWidth, toHeight]: readonly [number, number]) {
  const scale = Math.max(toWidth / width, toHeight / height);
  const w = toWidth / scale;
  const h = toHeight / scale;
  const kept = Math.min(1, scale);
  return { x: (width - w) / 2, y: (height - h) / 2, w, h, width: Math.max(1, Math.round(w * kept)), height: Math.max(1, Math.round(h * kept)) };
}

export async function readPicture(file: File, kind: keyof typeof SIZES): Promise<Uint8Array> {
  let picture: ImageBitmap;
  try {
    // Photos say which side is up; this turns them.
    picture = await createImageBitmap(file, { imageOrientation: "from-image" });
  } catch {
    throw new Error("Mova cannot read this picture. Try a JPG, PNG or WebP.");
  }
  const { x, y, w, h, width, height } = crop(picture.width, picture.height, SIZES[kind]);
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d");
  if (!context) throw new Error("Mova cannot read this picture.");
  context.imageSmoothingQuality = "high";
  context.drawImage(picture, x, y, w, h, 0, 0, width, height);
  picture.close();
  const jpeg = await canvas.convertToBlob({ type: "image/jpeg", quality: QUALITY });
  return new Uint8Array(await jpeg.arrayBuffer());
}
