import { useEffect, useRef, useState } from "preact/hooks";
import type { JSX } from "preact";
import { api } from "../../api/client";
import type { TranslationDict } from "../../i18n/en";
import type { SentenceExplanation } from "../../types";
import { BookmarkIcon } from "../Icons";

interface MarkdownViewProps {
  dict: TranslationDict;
  content: string;
  initialSection?: string;
  hideToolbar?: boolean;
  translationPairs?: Record<string, string> | null;
  readingLang?: string;
  bilingualStacked?: boolean;
  onHighlight: (payload: { quote: string; locator: { section?: string } }) => void;
}

export function normalizeSentenceKey(raw: string): string {
  return raw.replace(/\s+/g, " ").trim();
}

export function splitSentences(text: string): string[] {
  const clean = text.replace(/<br\s*\/?>/gi, " ").trim();
  if (!clean) return [];
  const parts: string[] = [];
  let start = 0;
  for (let i = 0; i < clean.length; i++) {
    const ch = clean[i];
    if (ch === "." || ch === "!" || ch === "?") {
      const next = clean[i + 1];
      const prev = clean[i - 1];
      const isEnd = next === undefined || next === " ";
      const isTinyAbbr =
        ch === "." &&
        prev !== undefined &&
        /[A-Z0-9]/.test(prev) &&
        (i < 2 || clean[i - 2] === " ");
      if (isEnd && !isTinyAbbr) {
        const seg = normalizeSentenceKey(clean.slice(start, i + 1));
        if (seg.length >= 2) parts.push(seg);
        start = i + 1;
      }
    }
  }
  const tail = normalizeSentenceKey(clean.slice(start));
  if (tail) parts.push(tail);
  return parts.length > 0 ? parts : [normalizeSentenceKey(clean)];
}

export function extractTranslatableSentences(md: string): string[] {
  const blocks = parseMarkdown(md);
  const seen = new Set<string>();
  const out: string[] = [];
  const pushText = (t: string) => {
    for (const s of splitSentences(t)) {
      const k = normalizeSentenceKey(s);
      if (k.length >= 3 && !seen.has(k)) {
        seen.add(k);
        out.push(k);
      }
    }
  };
  for (const b of blocks) {
    if (b.kind === "code" || b.kind === "hr") continue;
    if (b.kind === "table") {
      for (const h of b.headers ?? []) pushText(h);
      for (const row of b.rows ?? []) {
        for (const c of row) pushText(c);
      }
    } else if (b.kind === "ul" || b.kind === "ol") {
      for (const it of b.items ?? []) pushText(it);
    } else if (b.kind === "steps") {
      if (b.text) pushText(b.text);
      for (const it of b.items ?? []) pushText(it);
    } else {
      pushText(b.text);
    }
  }
  return out;
}

function slugifyHeading(text: string): string {
  return text
    .replace(/\*\*|\*|`|~~/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9\s-]/g, "")
    .trim()
    .replace(/\s+/g, "-");
}

function isSafeHttpUrl(url: string): boolean {
  return /^https?:\/\//i.test(url);
}

function stripNonLocalAssets(line: string): string {
  // Convert linked images [![alt](img){attrs}](url) into plain links [alt](url)
  let out = line.replace(
    /\[!\[([^\]]*)\]\([^)]+\)(?:\{[^}]*\})?\]\(([^()\s]*(?:\([^()\s]*\)[^()\s]*)*)\)/g,
    "[$1]($2)",
  );
  // Remove offline-unavailable relative images (keep http/https/hclmedia)
  out = out.replace(
    /!\[[^\]]*\]\((?!(?:https?:\/\/|hclmedia:\/\/))[^)]+\)/gi,
    "",
  );
  // Strip Kramdown/Pandoc attribute blocks like {: style="..." } or { width="256" }
  out = out.replace(/\{:[^}]*\}/g, "");
  out = out.replace(/\{\s*(?:width|height|style|class|align)\s*=[^}]*\}/gi, "");
  return out.trimEnd();
}

function preprocessMarkdown(md: string): string[] {
  const normalized = md.replace(/\r\n/g, "\n").replace(/^---\n[\s\S]*?\n---\n?/, "");
  const rawLines = normalized.split("\n");
  const out: string[] = [];
  let inFence = false;
  for (const line of rawLines) {
    if (line.trim().startsWith("```")) {
      inFence = !inFence;
      out.push(line);
      continue;
    }
    if (inFence) {
      out.push(line);
    } else {
      const cleaned = stripNonLocalAssets(line);
      out.push(
        cleaned.replace(/^(\s*)(.*)$/, (_, lead: string, rest: string) =>
          lead + rest.replace(/[ \t]{2,}/g, " "),
        ),
      );
    }
  }
  return out;
}

function isTableDivider(line: string): boolean {
  const trimmed = line.trim();
  return (
    /^\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?$/.test(trimmed) ||
    /^\|:?-{3,}:?\|$/.test(trimmed)
  );
}

function isHorizontalRule(line: string): boolean {
  return /^(?:[-*_]\s*){3,}$/.test(line.trim());
}

function splitTableRow(line: string): string[] {
  let s = line.trim();
  if (s.startsWith("|")) s = s.slice(1);
  if (s.endsWith("|") && !s.endsWith("\\|")) s = s.slice(0, -1);

  const cells: string[] = [];
  let cur = "";
  for (let i = 0; i < s.length; i++) {
    if (s[i] === "\\" && i + 1 < s.length && s[i + 1] === "|") {
      cur += "|";
      i++;
    } else if (s[i] === "|") {
      cells.push(cur.trim());
      cur = "";
    } else {
      cur += s[i];
    }
  }
  cells.push(cur.trim());
  return cells;
}

function parseAlignments(dividerLine: string): ("left" | "center" | "right")[] {
  return splitTableRow(dividerLine).map((cell) => {
    const starts = cell.startsWith(":");
    const ends = cell.endsWith(":");
    if (starts && ends) return "center";
    if (ends) return "right";
    return "left";
  });
}

function renderInline(text: string, depth = 0): (string | JSX.Element)[] {
  if (depth > 4) return [text];
  const tokens: (string | JSX.Element)[] = [];
  const pattern =
    /(`[^`]+`|<br\s*\/?>|\[([^\]]+)\]\(([^()\s]*(?:\([^()\s]*\)[^()\s]*)*)\)|<(https?:\/\/[^>\s]+)>|\*\*(?:(?!\*\*).)+\*\*|~~(?:(?!~~).)+~~|\*[^*\n]+\*)/gi;
  let last = 0;
  let m: RegExpExecArray | null;
  let key = 0;
  while ((m = pattern.exec(text)) !== null) {
    if (m.index > last) tokens.push(text.slice(last, m.index));
    const raw = m[0];
    if (raw.startsWith("`") && raw.endsWith("`")) {
      tokens.push(
        <code key={key++} class="md-inline-code">
          {raw.slice(1, -1)}
        </code>,
      );
    } else if (/^<br\s*\/?>$/i.test(raw)) {
      tokens.push(<br key={key++} />);
    } else if (m[2] !== undefined && m[3] !== undefined) {
      const label = m[2];
      const url = m[3];
      if (isSafeHttpUrl(url)) {
        tokens.push(
          <a
            key={key++}
            class="md-link"
            href={url}
            target="_blank"
            rel="noreferrer"
          >
            {renderInline(label, depth + 1)}
          </a>,
        );
      } else {
        tokens.push(
          <span key={key++} class="md-rel-ref">
            {renderInline(label, depth + 1)}
          </span>,
        );
      }
    } else if (m[4] !== undefined) {
      const url = m[4];
      tokens.push(
        <a
          key={key++}
          class="md-link"
          href={url}
          target="_blank"
          rel="noreferrer"
        >
          {url}
        </a>,
      );
    } else if (raw.startsWith("**") && raw.endsWith("**")) {
      tokens.push(
        <strong key={key++}>{renderInline(raw.slice(2, -2), depth + 1)}</strong>,
      );
    } else if (raw.startsWith("~~") && raw.endsWith("~~")) {
      tokens.push(
        <del key={key++}>{renderInline(raw.slice(2, -2), depth + 1)}</del>,
      );
    } else if (raw.startsWith("*") && raw.endsWith("*")) {
      tokens.push(
        <em key={key++}>{renderInline(raw.slice(1, -1), depth + 1)}</em>,
      );
    } else {
      tokens.push(raw);
    }
    last = m.index + raw.length;
  }
  if (last < text.length) tokens.push(text.slice(last));
  return tokens;
}

interface ParsedBlock {
  kind:
    | "h1"
    | "h2"
    | "h3"
    | "h4"
    | "p"
    | "quote"
    | "ul"
    | "ol"
    | "steps"
    | "code"
    | "table"
    | "hr";
  text: string;
  start?: number;
  items?: string[];
  headers?: string[];
  alignments?: ("left" | "center" | "right")[];
  rows?: string[][];
  section: string;
  id?: string;
}

const PROSE_EQ_START_RE =
  /^(?:Jadi|Maka|Karena|Sebuah|Seorang|Jika|Apakah|Berapa|Tentukan|Perhatikan|Rumus|Dengan|Di |The |In |A |For |When )\b/i;

function isOrderedListLine(trimmed: string): RegExpExecArray | null {
  return /^(\d+)\.(?:\s+|[A-Za-z])/.exec(trimmed);
}

function isAnswerLeadLine(trimmed: string): boolean {
  return /^(?:Jawab|Penyelesaian|Solusi)\s*:?$/i.test(trimmed);
}

function isEquationStepLine(trimmed: string): boolean {
  if (!trimmed) return false;
  if (/^=\s*\S/.test(trimmed)) return true;
  if (/^[a-e]\.\s+/i.test(trimmed)) return false;
  if (
    trimmed.length <= 120 &&
    trimmed.includes("=") &&
    !trimmed.includes("http://") &&
    !trimmed.includes("https://") &&
    !/[?!]$/.test(trimmed) &&
    !PROSE_EQ_START_RE.test(trimmed)
  ) {
    return true;
  }
  if (
    trimmed.length <= 90 &&
    trimmed.split(/\s+/).length <= 8 &&
    !/[.?!]$/.test(trimmed) &&
    (/[×÷√⋯^−]/.test(trimmed) || /[0-9a-zA-Z)]\s*\/\s*[0-9a-zA-Z(]/.test(trimmed))
  ) {
    return true;
  }
  return false;
}

function isShortFragment(trimmed: string): boolean {
  return (
    trimmed.length > 0 &&
    trimmed.length <= 34 &&
    !/[.?!]$/.test(trimmed) &&
    !/^[a-e]\.\s+/i.test(trimmed)
  );
}

function isBlockStart(lines: string[], idx: number): boolean {
  const t = lines[idx].trim();
  if (!t) return false;
  if (/^(#{1,6})\s+/.test(t)) return true;
  if (t.startsWith(">") || t.startsWith("```")) return true;
  if (isHorizontalRule(t)) return true;
  if (t.includes("|") && idx + 1 < lines.length && isTableDivider(lines[idx + 1])) {
    return true;
  }
  return false;
}

function nextNonBlankIndex(lines: string[], startIdx: number): number {
  let k = startIdx;
  while (k < lines.length && !lines[k].trim()) k++;
  return k;
}

function collectEquationSteps(lines: string[], startIdx: number): { items: string[]; nextIdx: number } {
  const items: string[] = [];
  let i = startIdx;
  while (i < lines.length) {
    const t = lines[i].trim();
    if (!t) {
      const k = nextNonBlankIndex(lines, i);
      if (k - i <= 2 && k < lines.length && /^=\s*\S/.test(lines[k].trim())) {
        i = k;
        continue;
      }
      break;
    }
    if (!isEquationStepLine(t)) break;
    items.push(t);
    i++;
  }
  return { items, nextIdx: i };
}

function parseMarkdown(md: string): ParsedBlock[] {
  const lines = preprocessMarkdown(md);
  const isLineStructured = /^\*Source:\s*Wikimedia\s*\(/m.test(md);
  const blocks: ParsedBlock[] = [];
  let currentSection = "";
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    if (!trimmed) {
      i++;
      continue;
    }

    if (trimmed.startsWith("```")) {
      const codeLines: string[] = [];
      i++;
      while (i < lines.length && !lines[i].trim().startsWith("```")) {
        codeLines.push(lines[i]);
        i++;
      }
      i++;
      blocks.push({
        kind: "code",
        text: codeLines.join("\n"),
        section: currentSection,
      });
      continue;
    }

    const headingMatch = /^(#{1,6})\s+(.+)$/.exec(trimmed);
    if (headingMatch) {
      const level = headingMatch[1].length;
      const text = headingMatch[2].trim();
      currentSection = text;
      const kind =
        level === 1 ? "h1" : level === 2 ? "h2" : level === 3 ? "h3" : "h4";
      blocks.push({
        kind,
        text,
        section: text,
        id: `sec-${slugifyHeading(text)}`,
      });
      i++;
      continue;
    }

    if (isHorizontalRule(trimmed)) {
      blocks.push({ kind: "hr", text: "", section: currentSection });
      i++;
      continue;
    }

    if (
      trimmed.includes("|") &&
      i + 1 < lines.length &&
      isTableDivider(lines[i + 1])
    ) {
      const headers = splitTableRow(trimmed);
      const alignments = parseAlignments(lines[i + 1]);
      i += 2;
      const rows: string[][] = [];
      while (i < lines.length) {
        const rt = lines[i].trim();
        if (
          !rt ||
          !rt.includes("|") ||
          rt.startsWith("#") ||
          rt.startsWith(">") ||
          rt.startsWith("```") ||
          isHorizontalRule(rt)
        ) {
          break;
        }
        const cells = splitTableRow(rt);
        const normalizedRow = headers.map((_, colIdx) => cells[colIdx] ?? "");
        rows.push(normalizedRow);
        i++;
      }
      blocks.push({
        kind: "table",
        text: "",
        headers,
        alignments,
        rows,
        section: currentSection,
      });
      continue;
    }

    if (trimmed.startsWith(">")) {
      const quoteLines: string[] = [];
      while (i < lines.length && lines[i].trim().startsWith(">")) {
        quoteLines.push(lines[i].trim().replace(/^>\s?/, ""));
        i++;
      }
      blocks.push({
        kind: "quote",
        text: quoteLines.join(" "),
        section: currentSection,
      });
      continue;
    }

    const isUl = /^[-*+]\s+/.test(trimmed);
    const olMatch = isOrderedListLine(trimmed);
    const isOl = !isUl && olMatch !== null;
    if (isUl || isOl) {
      const markerRe = isUl ? /^[-*+]\s+/ : /^\d+\.\s*/;
      const otherRe = isUl ? /^\d+\.(?:\s+|[A-Za-z])/ : /^[-*+]\s+/;
      const startNum = isOl ? parseInt(olMatch![1], 10) : 1;
      const items: string[] = [];
      let itemCount = 0;
      while (i < lines.length) {
        const curTrim = lines[i].trim();
        if (isUl) {
          if (!markerRe.test(curTrim)) break;
        } else {
          const curOl = isOrderedListLine(curTrim);
          if (!curOl) break;
          const curNum = parseInt(curOl[1], 10);
          // Break out if a nested or new list restarts at 1 after a higher-numbered lead item.
          if (itemCount > 0 && curNum === 1 && startNum > 1) break;
        }
        let itemText = curTrim.replace(markerRe, "");
        itemCount++;
        i++;

        while (i < lines.length) {
          const nextLine = lines[i];
          const nextTrim = nextLine.trim();
          if (!nextTrim) {
            const k = nextNonBlankIndex(lines, i);
            if (k < lines.length && (isUl ? markerRe.test(lines[k].trim()) : isOrderedListLine(lines[k].trim()) !== null)) {
              i = k;
              break;
            }
            if (
              k < lines.length &&
              /^\s{2,}\S/.test(lines[k]) &&
              !isBlockStart(lines, k) &&
              !isTableDivider(lines[k]) &&
              !otherRe.test(lines[k].trim())
            ) {
              itemText += " " + lines[k].trim();
              i = k + 1;
              continue;
            }
            i = k;
            break;
          }
          if (isUl ? markerRe.test(nextTrim) : isOrderedListLine(nextTrim) !== null) break;
          if (
            /^\s+\S/.test(nextLine) &&
            !isBlockStart(lines, i) &&
            !isTableDivider(nextLine) &&
            !otherRe.test(nextTrim)
          ) {
            itemText += " " + nextTrim;
            i++;
            continue;
          }
          break;
        }

        items.push(itemText);
      }
      blocks.push({
        kind: isUl ? "ul" : "ol",
        start: isOl ? startNum : undefined,
        text: "",
        items,
        section: currentSection,
      });
      continue;
    }

    const inlineAnswerMatch = /^(Jawab|Penyelesaian|Solusi)\s*:\s*(.+)$/i.exec(trimmed);
    if (inlineAnswerMatch && isEquationStepLine(inlineAnswerMatch[2].trim())) {
      const label = inlineAnswerMatch[1];
      const firstEq = inlineAnswerMatch[2].trim();
      const rest = collectEquationSteps(lines, i + 1);
      blocks.push({
        kind: "steps",
        text: label,
        items: [firstEq, ...rest.items],
        section: currentSection,
      });
      i = rest.nextIdx;
      continue;
    }

    if (isAnswerLeadLine(trimmed)) {
      const k = nextNonBlankIndex(lines, i + 1);
      if (k - (i + 1) <= 1 && k < lines.length && isEquationStepLine(lines[k].trim())) {
        const label = trimmed.replace(/\s*:$/, "");
        const rest = collectEquationSteps(lines, k);
        blocks.push({
          kind: "steps",
          text: label,
          items: rest.items,
          section: currentSection,
        });
        i = rest.nextIdx;
        continue;
      }
    }

    if (isEquationStepLine(trimmed)) {
      const eq = collectEquationSteps(lines, i);
      blocks.push({
        kind: "steps",
        text: "",
        items: eq.items,
        section: currentSection,
      });
      i = eq.nextIdx;
      continue;
    }

    if (isLineStructured) {
      if (isShortFragment(trimmed)) {
        const frags: string[] = [trimmed];
        i++;
        while (i < lines.length) {
          const nt = lines[i].trim();
          if (
            !nt ||
            isBlockStart(lines, i) ||
            /^[-*+]\s+/.test(nt) ||
            isOrderedListLine(nt) !== null ||
            isAnswerLeadLine(nt) ||
            isEquationStepLine(nt) ||
            !isShortFragment(nt)
          ) {
            break;
          }
          frags.push(nt);
          i++;
        }
        blocks.push({
          kind: "p",
          text: frags.join("<br />"),
          section: currentSection,
        });
      } else {
        blocks.push({
          kind: "p",
          text: trimmed,
          section: currentSection,
        });
        i++;
      }
      continue;
    }

    const paraLines: string[] = [];
    while (
      i < lines.length &&
      lines[i].trim() !== "" &&
      !isBlockStart(lines, i) &&
      !/^[-*+]\s+/.test(lines[i].trim()) &&
      isOrderedListLine(lines[i].trim()) === null &&
      !isEquationStepLine(lines[i].trim()) &&
      !isAnswerLeadLine(lines[i].trim()) &&
      !(paraLines.length > 0 && /^[a-e]\.\s+/i.test(lines[i].trim()))
    ) {
      paraLines.push(lines[i].trim());
      i++;
    }
    blocks.push({
      kind: "p",
      text: paraLines.join(" "),
      section: currentSection,
    });
  }

  return blocks;
}

export function MarkdownView({
  dict,
  content,
  initialSection,
  hideToolbar,
  translationPairs,
  readingLang,
  bilingualStacked,
  onHighlight,
}: MarkdownViewProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const wrapperRef = useRef<HTMLDivElement | null>(null);
  const closeTimerRef = useRef<number | null>(null);
  const explainCacheRef = useRef<Map<string, SentenceExplanation>>(new Map());

  const [selection, setSelection] = useState<{
    quote: string;
    section: string;
  } | null>(null);
  const [highlightedId, setHighlightedId] = useState<string | null>(null);
  const [hovered, setHovered] = useState<{
    original: string;
    translated: string;
    section: string;
    top: number;
    left: number;
    pinned: boolean;
  } | null>(null);
  const [explanation, setExplanation] = useState<SentenceExplanation | null>(null);
  const [explaining, setExplaining] = useState(false);

  const blocks = parseMarkdown(content);
  const hasTranslation = Boolean(
    translationPairs && Object.keys(translationPairs).length > 0,
  );

  useEffect(() => {
    setHovered(null);
    setExplanation(null);
  }, [content, readingLang]);

  function clearCloseTimer() {
    if (closeTimerRef.current !== null) {
      window.clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  }

  function scheduleClose() {
    clearCloseTimer();
    closeTimerRef.current = window.setTimeout(() => {
      setHovered((cur) => (cur?.pinned ? cur : null));
    }, 200);
  }

  function openInspector(
    el: HTMLElement,
    original: string,
    translated: string,
    section: string,
    pinned: boolean,
  ) {
    clearCloseTimer();
    const wrap = wrapperRef.current;
    if (!wrap) return;
    const rect = el.getBoundingClientRect();
    const wrapRect = wrap.getBoundingClientRect();
    const popWidth = Math.min(440, Math.max(260, wrapRect.width - 16));
    let left = rect.left - wrapRect.left;
    if (left + popWidth > wrapRect.width) {
      left = Math.max(0, wrapRect.width - popWidth);
    }
    const top = rect.bottom - wrapRect.top + 8;
    setHovered({ original, translated, section, top, left, pinned });
    const cacheKey = `${readingLang ?? "id"}::${original}`;
    const cached = explainCacheRef.current.get(cacheKey);
    setExplanation(cached ?? null);
  }

  function handleExplainCurrent() {
    if (!hovered || explaining) return;
    const cacheKey = `${readingLang ?? "id"}::${hovered.original}`;
    const cached = explainCacheRef.current.get(cacheKey);
    if (cached) {
      setExplanation(cached);
      return;
    }
    setExplaining(true);
    void api
      .explainSentence(
        hovered.original,
        hovered.translated,
        readingLang ?? "id",
      )
      .then((res) => {
        explainCacheRef.current.set(cacheKey, res);
        setExplanation(res);
      })
      .finally(() => setExplaining(false));
  }

  function renderTranslatedText(text: string, section: string): (string | JSX.Element)[] | (string | JSX.Element) {
    if (!hasTranslation || !translationPairs) return renderInline(text);
    const sentences = splitSentences(text);
    const nodes: (string | JSX.Element)[] = [];
    sentences.forEach((orig, idx) => {
      const key = normalizeSentenceKey(orig);
      const tr = translationPairs[key];
      if (!tr) {
        if (idx > 0) nodes.push(" ");
        nodes.push(...renderInline(orig));
        return;
      }
      const isInspected = hovered?.original === orig;
      if (idx > 0) nodes.push(" ");
      nodes.push(
        <span
          key={`tr-${idx}`}
          class={`md-tr-sent ${isInspected ? "active" : ""}`}
          tabIndex={0}
          onMouseEnter={(e) =>
            openInspector(e.currentTarget, orig, tr, section, false)
          }
          onMouseLeave={scheduleClose}
          onFocus={(e) =>
            openInspector(e.currentTarget, orig, tr, section, false)
          }
          onClick={(e) => {
            e.stopPropagation();
            openInspector(e.currentTarget, orig, tr, section, true);
          }}
        >
          {renderInline(tr)}
        </span>,
      );
    });
    return nodes;
  }

  useEffect(() => {
    if (!initialSection || !containerRef.current) return;
    const targetSlug = `sec-${slugifyHeading(initialSection)}`;
    const el =
      containerRef.current.querySelector(`[id="${targetSlug}"]`) ??
      Array.from(containerRef.current.querySelectorAll("[data-section]")).find(
        (node) =>
          (node.getAttribute("data-section") ?? "")
            .toLowerCase()
            .includes(initialSection.toLowerCase()),
      );
    if (el instanceof HTMLElement) {
      el.scrollIntoView({ behavior: "smooth", block: "center" });
      setHighlightedId(el.id || targetSlug);
      const t = window.setTimeout(() => setHighlightedId(null), 3200);
      return () => window.clearTimeout(t);
    }
  }, [initialSection, content]);

  function captureSelection() {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || !containerRef.current) {
      setSelection(null);
      return;
    }
    const text = sel.toString().trim();
    if (text.length < 3) {
      setSelection(null);
      return;
    }
    const anchor = sel.anchorNode;
    if (!anchor || !containerRef.current.contains(anchor)) {
      return;
    }
    let section = "";
    let el: HTMLElement | null =
      anchor instanceof HTMLElement ? anchor : anchor.parentElement;
    while (el && el !== containerRef.current) {
      const ds = el.getAttribute("data-section");
      if (ds) {
        section = ds;
        break;
      }
      el = el.parentElement;
    }
    setSelection({ quote: text, section });
  }

  const headings = blocks.filter(
    (b) => (b.kind === "h2" || b.kind === "h3") && b.id,
  );

  function jumpToHeading(id: string) {
    const el = containerRef.current?.querySelector(`[id="${id}"]`);
    if (el instanceof HTMLElement) {
      el.scrollIntoView({ behavior: "smooth", block: "start" });
      setHighlightedId(id);
      window.setTimeout(() => setHighlightedId(null), 2200);
    }
  }

  return (
    <div
      ref={wrapperRef}
      class="stack-sm md-reader-wrap"
      onClick={() => {
        if (hovered?.pinned) setHovered(null);
      }}
    >
      {!hideToolbar && selection && (
        <div class="md-selection-bar">
          <span class="field-help">{dict.reader.selectionHint}</span>
          <button
            type="button"
            class="btn btn-primary btn-sm"
            onClick={() => {
              onHighlight({
                quote: selection.quote,
                locator: selection.section ? { section: selection.section } : {},
              });
              window.getSelection()?.removeAllRanges();
              setSelection(null);
            }}
          >
            <BookmarkIcon size={13} />
            {dict.reader.createFromSelection}
          </button>
        </div>
      )}

      {!hideToolbar && headings.length >= 3 && (
        <nav class="md-outline" aria-label={dict.reader.outlineLabel}>
          <span class="md-outline-title">{dict.reader.outlineLabel}:</span>
          {headings.map((h) => (
            <button
              key={h.id}
              type="button"
              class="md-outline-link"
              onClick={() => h.id && jumpToHeading(h.id)}
            >
              {h.text.replace(/\*\*|\*|`|~~/g, "")}
            </button>
          ))}
        </nav>
      )}

      <article
        ref={containerRef}
        class="md-article"
        onMouseUp={captureSelection}
        onKeyUp={captureSelection}
      >
        {blocks.map((b, i) => {
          const isJumpTarget =
            b.id && highlightedId && b.id === highlightedId;
          const cls = isJumpTarget ? "md-jump-highlight" : undefined;
          switch (b.kind) {
            case "h1":
              return (
                <h1 key={i} id={b.id} data-section={b.section} class={`md-h1 ${cls ?? ""}`}>
                  {renderTranslatedText(b.text, b.section)}
                  {hasTranslation && bilingualStacked && (
                    <span class="md-orig-sub">{renderInline(b.text)}</span>
                  )}
                </h1>
              );
            case "h2":
              return (
                <h2 key={i} id={b.id} data-section={b.section} class={`md-h2 ${cls ?? ""}`}>
                  {renderTranslatedText(b.text, b.section)}
                  {hasTranslation && bilingualStacked && (
                    <span class="md-orig-sub">{renderInline(b.text)}</span>
                  )}
                </h2>
              );
            case "h3":
              return (
                <h3 key={i} id={b.id} data-section={b.section} class={`md-h3 ${cls ?? ""}`}>
                  {renderTranslatedText(b.text, b.section)}
                </h3>
              );
            case "h4":
              return (
                <h4 key={i} id={b.id} data-section={b.section} class={`md-h4 ${cls ?? ""}`}>
                  {renderTranslatedText(b.text, b.section)}
                </h4>
              );
            case "quote":
              return (
                <blockquote key={i} data-section={b.section} class="md-quote">
                  {renderTranslatedText(b.text, b.section)}
                  {hasTranslation && bilingualStacked && (
                    <span class="md-orig-sub">{renderInline(b.text)}</span>
                  )}
                </blockquote>
              );
            case "ul":
              return (
                <ul key={i} data-section={b.section} class="md-list">
                  {b.items?.map((it, j) => (
                    <li key={j}>
                      {renderTranslatedText(it, b.section)}
                      {hasTranslation && bilingualStacked && (
                        <span class="md-orig-sub">{renderInline(it)}</span>
                      )}
                    </li>
                  ))}
                </ul>
              );
            case "ol":
              return (
                <ol
                  key={i}
                  start={b.start && b.start !== 1 ? b.start : undefined}
                  data-section={b.section}
                  class="md-list"
                >
                  {b.items?.map((it, j) => (
                    <li key={j}>
                      {renderTranslatedText(it, b.section)}
                      {hasTranslation && bilingualStacked && (
                        <span class="md-orig-sub">{renderInline(it)}</span>
                      )}
                    </li>
                  ))}
                </ol>
              );
            case "steps":
              return (
                <div key={i} data-section={b.section} class="md-steps">
                  {b.text && (
                    <div class="md-steps-label">
                      {renderTranslatedText(b.text, b.section)}
                    </div>
                  )}
                  {b.items?.map((step, j) => (
                    <div
                      key={j}
                      class={`md-step-line ${/^\s*=/.test(step) ? "md-step-eq" : ""}`}
                    >
                      {renderTranslatedText(step, b.section)}
                      {hasTranslation && bilingualStacked && (
                        <span class="md-orig-sub">{renderInline(step)}</span>
                      )}
                    </div>
                  ))}
                </div>
              );
            case "code":
              return (
                <pre key={i} data-section={b.section} class="md-code-block">
                  <code>{b.text}</code>
                </pre>
              );
            case "hr":
              return <hr key={i} class="md-hr" />;
            case "table":
              return (
                <div key={i} data-section={b.section} class="md-table-wrap">
                  <table class="md-table">
                    <thead>
                      <tr>
                        {(b.headers ?? []).map((cell, cIdx) => (
                          <th
                            key={cIdx}
                            style={{ textAlign: b.alignments?.[cIdx] ?? "left" }}
                          >
                            {renderTranslatedText(cell, b.section)}
                          </th>
                        ))}
                      </tr>
                    </thead>
                    <tbody>
                      {(b.rows ?? []).map((row, rIdx) => (
                        <tr key={rIdx}>
                          {row.map((cell, cIdx) => (
                            <td
                              key={cIdx}
                              style={{ textAlign: b.alignments?.[cIdx] ?? "left" }}
                            >
                              {renderTranslatedText(cell, b.section)}
                            </td>
                          ))}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              );
            default:
              return (
                <p key={i} data-section={b.section} class="md-p">
                  {renderTranslatedText(b.text, b.section)}
                  {hasTranslation && bilingualStacked && (
                    <span class="md-orig-sub">{renderInline(b.text)}</span>
                  )}
                </p>
              );
          }
        })}
      </article>

      {hovered && (
        <div
          class="md-hover-popover"
          role="dialog"
          style={{ top: `${hovered.top}px`, left: `${hovered.left}px` }}
          onMouseEnter={clearCloseTimer}
          onMouseLeave={scheduleClose}
          onClick={(e) => e.stopPropagation()}
        >
          <div class="row-wrap" style={{ justifyContent: "space-between" }}>
            <span class="badge badge-info">{dict.reader.popoverOriginalLabel}</span>
            <button
              type="button"
              class="btn btn-sm btn-ghost"
              onClick={() => setHovered(null)}
            >
              {dict.reader.popoverCloseBtn}
            </button>
          </div>
          <p class="md-popover-orig">{renderInline(hovered.original)}</p>

          {explanation && (
            <div class="md-popover-explain stack-sm">
              <p style={{ margin: 0, fontSize: "13px", lineHeight: 1.55 }}>
                {explanation.summary}
              </p>
              {explanation.terms.length > 0 && (
                <div class="stack-sm" style={{ gap: "4px" }}>
                  <span class="field-help" style={{ fontWeight: 600 }}>
                    {dict.reader.popoverGlossaryLabel}
                  </span>
                  {explanation.terms.map((t) => (
                    <div key={t.term} class="md-glossary-item">
                      <strong>{t.term}:</strong> {t.meaning}
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          <div class="row-wrap">
            <button
              type="button"
              class="btn btn-sm"
              disabled={explaining}
              onClick={handleExplainCurrent}
            >
              {explaining
                ? dict.reader.popoverExplaining
                : dict.reader.popoverExplainBtn}
            </button>
            <button
              type="button"
              class="btn btn-primary btn-sm"
              onClick={() => {
                onHighlight({
                  quote: hovered.original,
                  locator: hovered.section ? { section: hovered.section } : {},
                });
                setHovered(null);
              }}
            >
              <BookmarkIcon size={12} />
              {dict.reader.popoverCaptureCardBtn}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
