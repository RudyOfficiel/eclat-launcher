/**
 * Petits effets sonores synthétisés avec l'API Web Audio.
 * Aucun fichier audio n'est téléchargé : quelques notes courtes et discrètes.
 */

let enabled = true;
let activated = false;
let context: AudioContext | null = null;

function audioContext(): AudioContext | null {
  if (typeof window === "undefined") return null;
  if (!context) {
    const Ctor =
      window.AudioContext ??
      (window as unknown as { webkitAudioContext?: typeof AudioContext })
        .webkitAudioContext;
    if (!Ctor) return null;
    try {
      context = new Ctor();
    } catch {
      return null;
    }
  }
  if (context.state === "suspended") {
    void context.resume().catch(() => undefined);
  }
  return context;
}

interface ToneOptions {
  freq: number;
  endFreq?: number;
  duration?: number;
  type?: OscillatorType;
  gain?: number;
  delay?: number;
}

function tone({
  freq,
  endFreq,
  duration = 0.1,
  type = "sine",
  gain = 0.035,
  delay = 0,
}: ToneOptions): void {
  if (!enabled || !activated) return;
  const ctx = audioContext();
  if (!ctx) return;
  const start = ctx.currentTime + delay;
  const oscillator = ctx.createOscillator();
  const amplifier = ctx.createGain();
  oscillator.type = type;
  oscillator.frequency.setValueAtTime(freq, start);
  if (endFreq) {
    oscillator.frequency.exponentialRampToValueAtTime(endFreq, start + duration);
  }
  amplifier.gain.setValueAtTime(0.0001, start);
  amplifier.gain.exponentialRampToValueAtTime(gain, start + 0.012);
  amplifier.gain.exponentialRampToValueAtTime(0.0001, start + duration);
  oscillator.connect(amplifier);
  amplifier.connect(ctx.destination);
  oscillator.start(start);
  oscillator.stop(start + duration + 0.03);
}

export function setSoundsEnabled(value: boolean): void {
  enabled = value;
}

export function installClickSounds(): () => void {
  if (typeof document === "undefined") return () => undefined;
  const onClick = (event: MouseEvent) => {
    const source = event.target;
    if (!(source instanceof Element)) return;
    const target = source.closest<HTMLElement>(
      "button, a, [role='button'], [role='switch'], [role='tab']",
    );
    if (!target) return;
    if (
      target.hasAttribute("disabled") ||
      target.getAttribute("aria-disabled") === "true"
    ) {
      return;
    }
    if (target.closest("[data-sound='off']")) return;
    activated = true;
    const kind = target.dataset.sound ?? "click";
    if (kind === "toggle") sounds.toggle();
    else if (kind === "launch") sounds.launch();
    else if (kind === "click") sounds.click();
  };
  document.addEventListener("click", onClick);
  return () => document.removeEventListener("click", onClick);
}

export const sounds = {
  click(): void {
    tone({ freq: 660, endFreq: 540, duration: 0.055, type: "triangle", gain: 0.022 });
  },
  toggle(): void {
    tone({ freq: 520, endFreq: 760, duration: 0.09, gain: 0.032 });
  },
  nav(): void {
    tone({ freq: 440, endFreq: 560, duration: 0.07, gain: 0.018 });
  },
  launch(): void {
    tone({ freq: 392, duration: 0.15, type: "triangle", gain: 0.038 });
    tone({ freq: 587.33, duration: 0.22, type: "triangle", gain: 0.032, delay: 0.075 });
  },
  success(): void {
    tone({ freq: 523.25, duration: 0.13, gain: 0.034 });
    tone({ freq: 659.25, duration: 0.15, gain: 0.03, delay: 0.065 });
    tone({ freq: 783.99, duration: 0.22, gain: 0.026, delay: 0.13 });
  },
  info(): void {
    tone({ freq: 587.33, endFreq: 659.25, duration: 0.12, gain: 0.026 });
  },
  error(): void {
    tone({ freq: 233, endFreq: 174, duration: 0.2, type: "triangle", gain: 0.032 });
  },
  badge(tier = "bronze"): void {
    // Petit arpège de victoire, plus riche pour les paliers élevés.
    tone({ freq: 523.25, duration: 0.16, type: "triangle", gain: 0.04 });
    tone({ freq: 659.25, duration: 0.16, type: "triangle", gain: 0.038, delay: 0.09 });
    tone({ freq: 783.99, duration: 0.18, type: "triangle", gain: 0.036, delay: 0.18 });
    tone({ freq: 1046.5, duration: 0.34, type: "sine", gain: 0.042, delay: 0.27 });
    tone({ freq: 1318.51, duration: 0.42, type: "sine", gain: 0.024, delay: 0.34 });
    if (tier === "gold" || tier === "platinum" || tier === "special") {
      tone({ freq: 392, duration: 0.5, type: "triangle", gain: 0.022, delay: 0.27 });
      tone({ freq: 1567.98, duration: 0.55, type: "sine", gain: 0.018, delay: 0.42 });
    }
  },
};
