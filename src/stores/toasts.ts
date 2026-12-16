import { create } from "zustand";
import { sounds } from "../lib/sound";

export type ToastTone = "success" | "error" | "info";

export interface Toast {
  id: string;
  tone: ToastTone;
  title: string;
  message?: string;
}

interface ToastStore {
  toasts: Toast[];
  push: (toast: Omit<Toast, "id">) => void;
  dismiss: (id: string) => void;
}

const MAX_VISIBLE_TOASTS = 4;

function newId(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return crypto.randomUUID();
  }
  return `toast-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

export const useToastStore = create<ToastStore>((set) => ({
  toasts: [],
  push: (toast) => {
    const id = newId();
    if (toast.tone === "success") sounds.success();
    else if (toast.tone === "error") sounds.error();
    else sounds.info();
    set((state) => ({
      // On borne le nombre de notifications visibles pour éviter d'empiler
      // les messages pendant une longue session.
      toasts: [...state.toasts, { ...toast, id }].slice(-MAX_VISIBLE_TOASTS),
    }));
    window.setTimeout(() => {
      set((state) => ({ toasts: state.toasts.filter((item) => item.id !== id) }));
    }, 6500);
  },
  dismiss: (id) =>
    set((state) => ({ toasts: state.toasts.filter((item) => item.id !== id) })),
}));
