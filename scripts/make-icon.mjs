import sharp from "sharp";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const source = fileURLToPath(new URL("../public/brand/app-icon.svg", import.meta.url));
const target = fileURLToPath(new URL("../src-tauri/icons/source.png", import.meta.url));
const svg = await readFile(source);

await sharp(svg, { density: 384 })
  .resize(1024, 1024)
  .png()
  .toFile(target);

console.log("Icon source written to src-tauri/icons/source.png");
