import { en, type TranslationDict } from "./en";
import { id } from "./id";
import type { Language } from "../types";

export function getDict(lang: Language): TranslationDict {
  return lang === "id" ? id : en;
}

export function domainLabel(dict: TranslationDict, tag: string): string {
  const trimmed = tag.trim();
  switch (trimmed.toLowerCase()) {
    case "cybersecurity":
      return dict.domains.cybersecurity;
    case "stem":
      return dict.domains.stem;
    case "language":
      return dict.domains.language;
    case "education":
      return dict.domains.education;
    case "other":
    case "":
      return dict.domains.other;
    default:
      return trimmed;
  }
}

export function formatCardsCount(lang: Language, count: number): string {
  if (lang === "id") return `${count} kartu`;
  return count === 1 ? "1 card" : `${count} cards`;
}

export function formatLocator(rawJson: string): string {
  try {
    const obj = JSON.parse(rawJson) as Record<string, unknown>;
    const parts: string[] = [];
    if (obj.section) parts.push(String(obj.section));
    if (obj.heading) parts.push(String(obj.heading));
    if (obj.page !== undefined && obj.page !== null && String(obj.page) !== "") {
      parts.push(`p. ${obj.page}`);
    }
    if (obj.start_ms !== undefined && obj.start_ms !== null) {
      const sec = Math.floor(Number(obj.start_ms) / 1000);
      const m = Math.floor(sec / 60);
      const s = String(sec % 60).padStart(2, "0");
      parts.push(`${m}:${s}`);
    }
    return parts.join(" · ") || "—";
  } catch {
    return rawJson || "—";
  }
}
