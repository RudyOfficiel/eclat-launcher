import { useEffect, useRef } from "react";
import { cn } from "../../lib/cn";

const UNIT = 8;
const WIDTH = 16 * UNIT;
const HEIGHT = 32 * UNIT;

// Découpes de la vue de face dans un skin 64x64 : (x, y, w, h, destX, destY) en pixels de skin.
const FRONT_CROPS: Array<[number, number, number, number, number, number]> = [
  [8, 8, 8, 8, 4, 0], // tête
  [40, 8, 8, 8, 4, 0], // chapeau
  [44, 20, 4, 12, 0, 8], // bras droit
  [44, 36, 4, 12, 0, 8], // manche droite
  [36, 52, 4, 12, 12, 8], // bras gauche
  [52, 52, 4, 12, 12, 8], // manche gauche
  [20, 20, 8, 12, 4, 8], // corps
  [20, 36, 8, 12, 4, 8], // veste
  [4, 20, 4, 12, 4, 20], // jambe droite
  [4, 36, 4, 12, 4, 20], // jambe droite (surcouche)
  [20, 52, 4, 12, 8, 20], // jambe gauche
  [4, 52, 4, 12, 8, 20], // jambe gauche (surcouche)
];

function drawDefaultSkin(ctx: CanvasRenderingContext2D) {
  const u = UNIT;
  const skin = "#d9a170";
  const hair = "#3b2a22";
  const shirt = "#4f8a8b";
  const shirtDark = "#3f7374";
  const pants = "#34446b";
  const shoes = "#2b2b33";

  // Tête.
  ctx.fillStyle = skin;
  ctx.fillRect(4 * u, 0, 8 * u, 8 * u);
  ctx.fillStyle = hair;
  ctx.fillRect(4 * u, 0, 8 * u, 2 * u);
  ctx.fillRect(4 * u, 2 * u, u, 3 * u);
  ctx.fillRect(11 * u, 2 * u, u, 3 * u);
  ctx.fillStyle = "#2a211c";
  ctx.fillRect(5 * u, 4 * u, 2 * u, u);
  ctx.fillRect(9 * u, 4 * u, 2 * u, u);
  ctx.fillStyle = "#8f5a41";
  ctx.fillRect(7 * u, 6 * u, 2 * u, u);

  // Bras.
  ctx.fillStyle = shirt;
  ctx.fillRect(0, 8 * u, 4 * u, 8 * u);
  ctx.fillRect(12 * u, 8 * u, 4 * u, 8 * u);
  ctx.fillStyle = skin;
  ctx.fillRect(0, 16 * u, 4 * u, 4 * u);
  ctx.fillRect(12 * u, 16 * u, 4 * u, 4 * u);

  // Corps.
  ctx.fillStyle = shirt;
  ctx.fillRect(4 * u, 8 * u, 8 * u, 9 * u);
  ctx.fillStyle = shirtDark;
  ctx.fillRect(4 * u, 8 * u, 8 * u, u);
  ctx.fillRect(7 * u, 9 * u, 2 * u, 8 * u);
  ctx.fillStyle = pants;
  ctx.fillRect(4 * u, 17 * u, 8 * u, 3 * u);

  // Jambes.
  ctx.fillStyle = pants;
  ctx.fillRect(4 * u, 20 * u, 4 * u, 9 * u);
  ctx.fillRect(8 * u, 20 * u, 4 * u, 9 * u);
  ctx.fillStyle = shoes;
  ctx.fillRect(4 * u, 29 * u, 4 * u, 3 * u);
  ctx.fillRect(8 * u, 29 * u, 4 * u, 3 * u);
}

export function SkinPreview({
  image,
  className,
}: {
  image: string | null;
  className?: string;
}) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.imageSmoothingEnabled = false;

    if (!image) {
      drawDefaultSkin(ctx);
      return;
    }

    let cancelled = false;
    const bitmap = new Image();
    bitmap.onload = () => {
      if (cancelled) return;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.imageSmoothingEnabled = false;
      for (const [sx, sy, sw, sh, dx, dy] of FRONT_CROPS) {
        ctx.drawImage(
          bitmap,
          sx,
          sy,
          sw,
          sh,
          dx * UNIT,
          dy * UNIT,
          sw * UNIT,
          sh * UNIT,
        );
      }
    };
    bitmap.src = image;
    return () => {
      cancelled = true;
    };
  }, [image]);

  return (
    <canvas
      ref={canvasRef}
      width={WIDTH}
      height={HEIGHT}
      aria-hidden
      className={cn("block h-auto w-auto [image-rendering:pixelated]", className)}
    />
  );
}
