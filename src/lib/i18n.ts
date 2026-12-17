import { useSyncExternalStore } from "react";
import { messages as shellMessages, patterns as shellPatterns } from "./i18n/en/shell";
import { messages as libraryMessages, patterns as libraryPatterns } from "./i18n/en/library";
import { messages as accountMessages, patterns as accountPatterns } from "./i18n/en/account";
import { messages as playMessages, patterns as playPatterns } from "./i18n/en/play";
import { messages as changelogMessages, patterns as changelogPatterns } from "./i18n/en/changelog";
import { messages as skinsMessages, patterns as skinsPatterns } from "./i18n/en/skins";

export type Language = "fr" | "en";

/** Translation pair: a pattern matching French backend text and its English replacement. */
export type Pattern = [RegExp, string];

const dictionary: Record<string, string> = {
  ...shellMessages,
  ...libraryMessages,
  ...accountMessages,
  ...playMessages,
  ...changelogMessages,
  ...skinsMessages,
};

const patterns: Pattern[] = [
  ...shellPatterns,
  ...libraryPatterns,
  ...accountPatterns,
  ...playPatterns,
  ...changelogPatterns,
  ...skinsPatterns,
];

let language: Language = "fr";
const listeners = new Set<() => void>();

export function setLanguage(value: string): void {
  const next: Language = value === "en" ? "en" : "fr";
  if (next === language) return;
  language = next;
  listeners.forEach((listener) => listener());
}

export function getLanguage(): Language {
  return language;
}

/** Locale used by Intl.DateTimeFormat and number formatting. */
export function locale(): string {
  return language === "en" ? "en-US" : "fr-FR";
}

/**
 * Translates a French source string used as its own key. Missing English
 * entries fall back to the French text so a missing translation is visible.
 */
export function translate(
  source: string,
  vars?: Record<string, string | number>,
): string {
  let result = source;
  if (language === "en") {
    if (Object.prototype.hasOwnProperty.call(dictionary, source)) {
      result = dictionary[source];
    } else {
      for (const [pattern, replacement] of patterns) {
        if (pattern.test(source)) {
          result = source.replace(pattern, replacement);
          break;
        }
      }
    }
  }
  if (vars) {
    for (const [key, value] of Object.entries(vars)) {
      result = result.split(`{${key}}`).join(String(value));
    }
  }
  return result;
}

/** Non-reactive translator for strings built outside React components. */
export const t = translate;

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Reactive translator: the component re-renders when the language changes. */
export function useT(): (source: string, vars?: Record<string, string | number>) => string {
  useSyncExternalStore(subscribe, getLanguage, getLanguage);
  return translate;
}

/** True when the English dictionary has an exact entry for this source text. */
export function hasEnglish(source: string): boolean {
  return Object.prototype.hasOwnProperty.call(dictionary, source);
}
