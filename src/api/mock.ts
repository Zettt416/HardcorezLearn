import type {
  ActiveFocusSession,
  AddSkillEvidenceInput,
  AppSettings,
  AssetDetail,
  AssetRecord,
  CodingTaskRecord,
  CollectionRecord,
  CreateAssetInput,
  CreateCollectionInput,
  CreateItemInput,
  CreateRoleInput,
  CreateRoleSkillInput,
  CreateScheduleInput,
  CreateSourceInput,
  DashboardSummary,
  FocusSessionHistoryRecord,
  FtsSearchHit,
  LearningItemDetail,
  MasteryReport,
  ReviewResult,
  RoleDetail,
  RunOutcome,
  SourceRecord,
  StartAdhocSessionInput,
  StudyScheduleRecord,
  UpdateItemInput,
} from "../types";

const STARTER_DOCS: Record<string, string> = {
  "starter/cybersec/nist-csf-2-govern.md": `# NIST Cybersecurity Framework 2.0 (CSWP 29)

Official reference: National Institute of Standards and Technology (NIST), February 2024. License: Public Domain (U.S. Government Work).

## 2.1 Core Functions

The CSF Core organizes cybersecurity outcomes into six high-level Functions: **Govern**, **Identify**, **Protect**, **Detect**, **Respond**, and **Recover**.

> The Govern (GV) Function establishes and monitors the organization's cybersecurity risk management strategy, expectations, and policy.

## Why Govern Matters

Unlike CSF 1.1 (which had five Functions), CSF 2.0 elevates governance to a cross-cutting Function informing how an organization prioritizes and achieves outcomes across all other Functions.`,
  "starter/cybersec/owasp-top10-2021-a01.md": `# A01:2021 – Broken Access Control

Official reference: OWASP Top 10:2021. License: CC BY-SA 4.0.

## A01:2021 Overview

> Broken Access Control moves up from the fifth position; 94% of applications were tested for some form of broken access control with the average incidence rate of 3.81%.

Access control enforces policy such that users cannot act outside of their intended permissions.

## Key Prevention Controls

- Except for public resources, deny by default.
- Implement access control mechanisms once and re-use them throughout the application.
- Enforce record ownership and server-side authorization checks on every request.`,
  "starter/cybersec/mitre-attack-tactics-techniques.md": `# MITRE ATT&CK Design & Philosophy

Official reference: The MITRE Corporation (ATT&CK Enterprise). License: Apache 2.0 / MITRE Terms.

## Core Concepts

> Tactics represent the "why" of an ATT&CK technique or sub-technique. It is the adversary's tactical goal: the reason for performing an action.

**Techniques** represent "how" an adversary achieves a tactical goal by performing an action (for example, dumping credentials to achieve Credential Access).`,
};

// Lightweight in-memory fallback strictly for non-Tauri browser preview.
const settings: AppSettings = {
  library_dir: "D:\\HardcorezLearnData",
  language: "en",
  theme: "light",
  daily_new_limit: 20,
  daily_review_limit: 100,
  leech_threshold: 5,
  desired_retention: 0.9,
  ai_enabled: false,
  ai_ollama_url: "http://127.0.0.1:11434",
  ai_model: "llama3.2:3b",
};

let nextId = 100;
const sources: SourceRecord[] = [
  {
    id: 1,
    slug: "nist-csf",
    name: "NIST Cybersecurity Framework 2.0",
    verifier_org: "National Institute of Standards and Technology (NIST)",
    trust_tier: "tier1",
    license: "Public Domain (U.S. Gov Work)",
    origin_url: "https://www.nist.gov/cyberframework",
    adapter_type: "local_pack",
    domain_tag: "cybersecurity",
    synced_at: null,
    collection_count: 0,
    item_count: 0,
  },
  {
    id: 2,
    slug: "owasp",
    name: "OWASP Top 10 & Security Guides",
    verifier_org: "OWASP Foundation",
    trust_tier: "tier1",
    license: "CC BY-SA 4.0",
    origin_url: "https://owasp.org/www-project-top-ten/",
    adapter_type: "oer_git",
    domain_tag: "cybersecurity",
    synced_at: null,
    collection_count: 0,
    item_count: 0,
  },
  {
    id: 3,
    slug: "mitre-attack",
    name: "MITRE ATT&CK Enterprise",
    verifier_org: "The MITRE Corporation",
    trust_tier: "tier1",
    license: "Apache 2.0 / MITRE Terms",
    origin_url: "https://attack.mitre.org/",
    adapter_type: "oer_git",
    domain_tag: "cybersecurity",
    synced_at: null,
    collection_count: 0,
    item_count: 0,
  },
  {
    id: 4,
    slug: "openstax",
    name: "OpenStax Textbooks",
    verifier_org: "Rice University",
    trust_tier: "tier1",
    license: "CC BY 4.0",
    origin_url: "https://openstax.org/",
    adapter_type: "oer_git",
    domain_tag: "stem",
    synced_at: null,
    collection_count: 0,
    item_count: 0,
  },
  {
    id: 5,
    slug: "japan-foundation-irodori",
    name: "Irodori: Japanese for Life in Japan",
    verifier_org: "The Japan Foundation",
    trust_tier: "tier1",
    license: "CC BY-NC-SA 4.0 (Personal Offline)",
    origin_url: "https://www.irodori.jpf.go.jp/en/",
    adapter_type: "local_pack",
    domain_tag: "language",
    synced_at: null,
    collection_count: 0,
    item_count: 0,
  },
];

const collections: CollectionRecord[] = [];
const assets: AssetRecord[] = [];
const items: LearningItemDetail[] = [];
const codingTasks: CodingTaskRecord[] = [];
const completedAssets = new Set<number>();
const customRoles: RoleDetail[] = [];
const mockSchedules: StudyScheduleRecord[] = [];
const mockFocusHistory: FocusSessionHistoryRecord[] = [];
let mockActiveFocus: ActiveFocusSession | null = null;
let reviewedToday = 0;

function buildMockRoles(): RoleDetail[] {
  const cyber: RoleDetail = {
    id: 1,
    slug: "beginner-cybersec-engineer",
    name: "Beginner Cybersecurity Engineer (AppSec & Web)",
    domain_tag: "cybersecurity",
    description:
      "Balanced path covering web vulnerabilities, cryptography hygiene, defensive coding patches, verification, and honest foundational gaps.",
    is_builtin: true,
    readiness_pct: 0,
    skills_total: 2,
    skills_mastered: 0,
    skills_covered: 0,
    skills_gap: 1,
    skills: [
      {
        id: 11,
        role_id: 1,
        slug: "injection-input",
        name: "Injection & Input Defense",
        description:
          "Prevent SQL injection, XSS, and path traversal using parameterized queries, output escaping, and canonicalization.",
        target_level: 10,
        current_level: 0,
        weight_read: 2,
        weight_retain: 3,
        weight_prove: 5,
        read_score: 0,
        retain_score: 0,
        prove_score: 0,
        stage: "not_started",
        coverage_status: "partial",
        is_rusty: false,
        assets_total: 0,
        assets_completed: 0,
        read_target: 0,
        cards_total: 0,
        avg_stability_days: 0,
        avg_retrievability_pct: 0,
        coding_total: 0,
        coding_passed: 0,
        proofs_completed: 0,
        prove_target: 2,
        matched_assets: [],
        matched_coding: [],
        evidences: [],
        recommended_sources: [
          { kind: "catalog", channel_id: "owasp-top10", url: null, label: "OWASP Top 10:2021" },
          { kind: "external", channel_id: null, url: "https://portswigger.net/web-security/sql-injection", label: "PortSwigger: SQLi Labs" },
        ],
      },
      {
        id: 12,
        role_id: 1,
        slug: "networking-linux-foundations",
        name: "Networking, HTTP & Linux CLI",
        description: "TCP/IP, DNS, HTTP/TLS headers, cookies, CORS, and Linux CLI inspection.",
        target_level: 10,
        current_level: 0,
        weight_read: 2,
        weight_retain: 3,
        weight_prove: 5,
        read_score: 0,
        retain_score: 0,
        prove_score: 0,
        stage: "gap",
        coverage_status: "gap",
        is_rusty: false,
        assets_total: 0,
        assets_completed: 0,
        read_target: 0,
        cards_total: 0,
        avg_stability_days: 0,
        avg_retrievability_pct: 0,
        coding_total: 0,
        coding_passed: 0,
        proofs_completed: 0,
        prove_target: 2,
        matched_assets: [],
        matched_coding: [],
        evidences: [],
        recommended_sources: [
          { kind: "external", channel_id: null, url: "https://missing.csail.mit.edu/", label: "MIT Missing Semester" },
          { kind: "external", channel_id: null, url: "https://overthewire.org/wargames/bandit/", label: "OverTheWire Bandit" },
        ],
      },
    ],
  };
  return [cyber, ...customRoles];
}

function makePreviews() {
  return [
    { rating: 1, interval_seconds: 600, label: "10m" },
    { rating: 2, interval_seconds: 43200, label: "12h" },
    { rating: 3, interval_seconds: 259200, label: "3d" },
    { rating: 4, interval_seconds: 1382400, label: "16d" },
  ];
}

function recalcCounts() {
  for (const s of sources) {
    s.collection_count = collections.filter((c) => c.source_id === s.id).length;
    s.item_count = items.filter((i) => i.source_id === s.id).length;
  }
  for (const c of collections) {
    c.asset_count = assets.filter((a) => a.collection_id === c.id).length;
  }
}

function seedStarter(): number {
  if (assets.some((a) => a.rel_path.startsWith("starter/cybersec/"))) return 0;
  const now = new Date().toISOString();
  const defs = [
    {
      sid: 1,
      colTitle: "NIST CSF 2.0 (CSWP 29)",
      assetTitle: "NIST CSF 2.0 Core Functions",
      relPath: "starter/cybersec/nist-csf-2-govern.md",
      locator: '{"section":"2.1 Core Functions","page":6}',
      type: "flashcard" as const,
      prompt:
        "What new top-level Function was introduced in NIST CSF 2.0 to emphasize cybersecurity risk management strategy and oversight?",
      answer:
        "Govern (GV) — added alongside Identify, Protect, Detect, Respond, and Recover to establish, communicate, and monitor the organization's cybersecurity risk management strategy, expectations, and policy.",
      quote:
        "The Govern (GV) Function establishes and monitors the organization's cybersecurity risk management strategy, expectations, and policy.",
    },
    {
      sid: 2,
      colTitle: "OWASP Top 10:2021",
      assetTitle: "A01:2021 – Broken Access Control",
      relPath: "starter/cybersec/owasp-top10-2021-a01.md",
      locator: '{"section":"A01:2021 Overview"}',
      type: "cloze" as const,
      prompt:
        "In OWASP Top 10:2021, {{c1::Broken Access Control}} moved up from fifth position to rank #1.",
      answer:
        "Broken Access Control — enforces policy such that users cannot act outside of their intended permissions.",
      quote:
        "Broken Access Control moves up from the fifth position; 94% of applications were tested for some form of broken access control with the average incidence rate of 3.81%.",
    },
    {
      sid: 3,
      colTitle: "MITRE ATT&CK Design & Philosophy",
      assetTitle: "Tactics vs. Techniques",
      relPath: "starter/cybersec/mitre-attack-tactics-techniques.md",
      locator: '{"section":"Core Concepts"}',
      type: "flashcard" as const,
      prompt: "In MITRE ATT&CK, how do Tactics differ from Techniques?",
      answer:
        "Tactics represent the adversary's tactical goal (the 'why' of an action), while Techniques represent 'how' an adversary achieves that tactical goal.",
      quote:
        'Tactics represent the "why" of an ATT&CK technique or sub-technique. It is the adversary\'s tactical goal: the reason for performing an action.',
    },
  ];
  for (const d of defs) {
    const src = sources.find((s) => s.id === d.sid)!;
    const cid = nextId++;
    collections.push({
      id: cid,
      source_id: src.id,
      source_name: src.name,
      title: d.colTitle,
      external_id: null,
      version_label: null,
      local_root_path: null,
      asset_count: 1,
    });
    const aid = nextId++;
    assets.push({
      id: aid,
      collection_id: cid,
      collection_title: d.colTitle,
      source_id: src.id,
      source_name: src.name,
      title: d.assetTitle,
      asset_type: "markdown",
      rel_path: d.relPath,
      checksum_sha256: null,
      meta_json: null,
    });
    items.push({
      id: nextId++,
      asset_id: aid,
      asset_title: d.assetTitle,
      asset_type: "markdown",
      asset_rel_path: d.relPath,
      collection_id: cid,
      collection_title: d.colTitle,
      source_id: src.id,
      source_slug: src.slug,
      source_name: src.name,
      verifier_org: src.verifier_org,
      trust_tier: src.trust_tier,
      license: src.license,
      origin_url: src.origin_url,
      domain_tag: src.domain_tag,
      item_type: d.type,
      prompt: d.prompt,
      answer: d.answer,
      locator_json: d.locator,
      verbatim_quote: d.quote,
      origin: "official",
      verify_status: "verified",
      flag_reason: null,
      created_at: now,
      updated_at: now,
      due_at: now,
      last_reviewed_at: null,
      stability: 0,
      difficulty: 0,
      reps: 0,
      lapses: 0,
      state: 0,
      is_leech: false,
      previews: makePreviews(),
    });
  }
  recalcCounts();
  return defs.length;
}

export async function mockInvoke<T>(
  cmd: string,
  args: Record<string, unknown> = {},
): Promise<T> {
  const now = new Date().toISOString();
  switch (cmd) {
    case "get_settings":
      return { ...settings } as T;
    case "update_settings": {
      Object.assign(settings, args.settings);
      return { ...settings } as T;
    }
    case "get_dashboard_summary": {
      recalcCounts();
      const due = items.filter(
        (i) => i.verify_status === "verified" && i.due_at <= now,
      );
      const counts = new Map<string, number>();
      for (const i of items) {
        counts.set(i.domain_tag, (counts.get(i.domain_tag) ?? 0) + 1);
      }
      const summary: DashboardSummary = {
        due_total: due.length,
        due_new: due.filter((i) => i.state === 0).length,
        due_review: due.filter((i) => i.state !== 0).length,
        reviewed_today: reviewedToday,
        total_items: items.length,
        verified_items: items.filter((i) => i.verify_status === "verified").length,
        leech_count: items.filter((i) => i.is_leech).length,
        flagged_count: items.filter((i) => i.verify_status === "flagged").length,
        draft_count: items.filter((i) => i.verify_status === "draft").length,
        source_count: sources.length,
        asset_count: assets.length,
        domain_counts: Array.from(counts.entries()).map(([domain_tag, count]) => ({
          domain_tag,
          count,
        })),
      };
      return summary as T;
    }
    case "get_due_queue": {
      const df = args.domainFilter as string | null;
      const sf = args.sourceIdFilter as number | null;
      return items.filter(
        (i) =>
          i.verify_status === "verified" &&
          i.due_at <= now &&
          (!df || i.domain_tag === df) &&
          (!sf || i.source_id === sf),
      ) as T;
    }
    case "submit_review": {
      const id = args.itemId as number;
      const rating = args.rating as number;
      const item = items.find((i) => i.id === id);
      if (!item) throw new Error("Item not found");
      const secsMap: Record<number, number> = {
        1: 600,
        2: 43200,
        3: 259200,
        4: 1382400,
      };
      const secs = secsMap[rating] ?? 259200;
      const labelMap: Record<number, string> = {
        1: "10m",
        2: "12h",
        3: "3d",
        4: "16d",
      };
      item.reps += 1;
      if (rating === 1) {
        item.lapses += 1;
        item.is_leech = item.lapses >= settings.leech_threshold;
        item.state = 3;
      } else {
        item.state = 2;
        item.stability = Math.max(1, item.stability + (rating === 4 ? 8 : 3));
      }
      item.difficulty = Math.min(10, Math.max(1, item.difficulty || 5));
      item.last_reviewed_at = now;
      item.due_at = new Date(Date.now() + secs * 1000).toISOString();
      reviewedToday += 1;
      const res: ReviewResult = {
        item_id: id,
        rating,
        next_due_at: item.due_at,
        interval_seconds: secs,
        interval_label: labelMap[rating] ?? "3d",
        stability: item.stability,
        difficulty: item.difficulty,
        reps: item.reps,
        lapses: item.lapses,
        state: item.state,
        is_leech: item.is_leech,
      };
      return res as T;
    }
    case "get_mastery_report": {
      const verified = items.filter((i) => i.verify_status === "verified");
      const mastered = verified.filter((i) => i.state === 2 && i.stability >= 21).length;
      const codedPassed = codingTasks.filter((t) => t.last_passed).length;
      const domainTags = Array.from(
        new Set([
          ...verified.map((i) => i.domain_tag),
          ...codingTasks.map((t) => t.domain_tag),
        ]),
      );
      const domains = domainTags.map((tag) => {
        const dc = verified.filter((i) => i.domain_tag === tag);
        const dt = codingTasks.filter((t) => t.domain_tag === tag);
        const avgS = dc.length ? dc.reduce((a, b) => a + b.stability, 0) / dc.length : 0;
        const avgR = dc.length
          ? dc.reduce((a, b) => a + (b.state === 0 ? 0 : 92), 0) / dc.length
          : 0;
        const cPassed = dt.filter((t) => t.last_passed).length;
        const cardPct = dc.length ? Math.min(100, (avgS / 21) * 100) : 0;
        const codePct = dt.length ? (cPassed / dt.length) * 100 : 0;
        const masteryPct =
          dc.length && dt.length ? cardPct * 0.65 + codePct * 0.35 : dc.length ? cardPct : codePct;
        return {
          domain_tag: tag,
          total_cards: dc.length,
          mastered_cards: dc.filter((i) => i.state === 2 && i.stability >= 21).length,
          reviewing_cards: dc.filter((i) => i.state !== 0 && i.stability < 21).length,
          new_cards: dc.filter((i) => i.state === 0).length,
          leech_cards: dc.filter((i) => i.is_leech).length,
          avg_stability_days: avgS,
          avg_retrievability_pct: avgR,
          coding_tasks_total: dt.length,
          coding_tasks_passed: cPassed,
          mastery_pct: masteryPct,
        };
      });
      const srcIds = Array.from(new Set(verified.map((i) => i.source_id)));
      const srcRows = srcIds.map((sid) => {
        const sc = verified.filter((i) => i.source_id === sid);
        const src = sources.find((s) => s.id === sid)!;
        const avgS = sc.reduce((a, b) => a + b.stability, 0) / sc.length;
        return {
          source_id: sid,
          source_name: src.name,
          verifier_org: src.verifier_org,
          domain_tag: src.domain_tag,
          license: src.license,
          total_cards: sc.length,
          mastered_cards: sc.filter((i) => i.state === 2 && i.stability >= 21).length,
          due_cards: sc.filter((i) => i.due_at <= now).length,
          leech_cards: sc.filter((i) => i.is_leech).length,
          avg_stability_days: avgS,
          mastery_pct: Math.min(100, (avgS / 21) * 100),
        };
      });
      const overall = domains.length
        ? domains.reduce((a, b) => a + b.mastery_pct, 0) / domains.length
        : 0;
      const report: MasteryReport = {
        overall_mastery_pct: overall,
        total_verified_cards: verified.length,
        mastered_cards: mastered,
        avg_stability_days: verified.length
          ? verified.reduce((a, b) => a + b.stability, 0) / verified.length
          : 0,
        coding_tasks_total: codingTasks.length,
        coding_tasks_passed: codedPassed,
        domains,
        sources: srcRows,
      };
      return report as T;
    }
    case "flag_item": {
      const item = items.find((i) => i.id === args.itemId);
      if (item) {
        item.verify_status = "flagged";
        item.flag_reason = String(args.reason ?? "");
      }
      return undefined as T;
    }
    case "unflag_item": {
      const item = items.find((i) => i.id === args.itemId);
      if (item) {
        item.verify_status = "verified";
        item.flag_reason = null;
      }
      return undefined as T;
    }
    case "list_sources":
      recalcCounts();
      return [...sources] as T;
    case "create_source": {
      const inp = args.input as CreateSourceInput;
      const id = nextId++;
      sources.push({
        id,
        ...inp,
        synced_at: null,
        collection_count: 0,
        item_count: 0,
      });
      return id as T;
    }
    case "list_collections": {
      const sid = args.sourceId as number | null;
      return collections.filter((c) => !sid || c.source_id === sid) as T;
    }
    case "create_collection": {
      const inp = args.input as CreateCollectionInput;
      const src = sources.find((s) => s.id === inp.source_id)!;
      const id = nextId++;
      collections.push({
        id,
        source_id: inp.source_id,
        source_name: src.name,
        title: inp.title,
        external_id: inp.external_id,
        version_label: inp.version_label,
        local_root_path: inp.local_root_path,
        asset_count: 0,
      });
      recalcCounts();
      return id as T;
    }
    case "list_assets": {
      const cid = args.collectionId as number | null;
      return assets.filter((a) => !cid || a.collection_id === cid) as T;
    }
    case "list_assets_detailed": {
      const df = args.domainFilter as string | null;
      const sf = args.sourceIdFilter as number | null;
      return assets
        .map((a): AssetDetail => {
          const src = sources.find((s) => s.id === a.source_id)!;
          return {
            ...a,
            source_slug: src.slug,
            verifier_org: src.verifier_org,
            trust_tier: src.trust_tier,
            license: src.license,
            origin_url: src.origin_url,
            domain_tag: src.domain_tag,
            item_count: items.filter((i) => i.asset_id === a.id).length,
            completed_at: completedAssets.has(a.id) ? new Date().toISOString() : null,
          };
        })
        .filter((d) => (!df || d.domain_tag === df) && (!sf || d.source_id === sf)) as T;
    }
    case "get_asset_detail": {
      const aid = args.assetId as number;
      const a = assets.find((x) => x.id === aid);
      if (!a) throw new Error(`Asset ${aid} not found`);
      const src = sources.find((s) => s.id === a.source_id)!;
      const detail: AssetDetail = {
        ...a,
        source_slug: src.slug,
        verifier_org: src.verifier_org,
        trust_tier: src.trust_tier,
        license: src.license,
        origin_url: src.origin_url,
        domain_tag: src.domain_tag,
        item_count: items.filter((i) => i.asset_id === a.id).length,
        completed_at: completedAssets.has(a.id) ? new Date().toISOString() : null,
      };
      return detail as T;
    }
    case "read_asset_text": {
      const aid = args.assetId as number;
      const a = assets.find((x) => x.id === aid);
      if (!a) throw new Error(`Asset ${aid} not found`);
      return (STARTER_DOCS[a.rel_path] ?? `# ${a.title}\n\n(Browser preview sample)`) as T;
    }
    case "delete_asset": {
      const aid = args.assetId as number;
      const idx = assets.findIndex((x) => x.id === aid);
      if (idx >= 0) assets.splice(idx, 1);
      for (let i = items.length - 1; i >= 0; i--) {
        if (items[i].asset_id === aid) items.splice(i, 1);
      }
      recalcCounts();
      return undefined as T;
    }
    case "create_asset": {
      const inp = args.input as CreateAssetInput;
      const col = collections.find((c) => c.id === inp.collection_id)!;
      const id = nextId++;
      assets.push({
        id,
        collection_id: col.id,
        collection_title: col.title,
        source_id: col.source_id,
        source_name: col.source_name,
        title: inp.title,
        asset_type: inp.asset_type,
        rel_path: inp.rel_path,
        checksum_sha256: inp.checksum_sha256,
        meta_json: inp.meta_json,
      });
      recalcCounts();
      return id as T;
    }
    case "create_learning_item": {
      const inp = args.input as CreateItemInput;
      if (!inp.verbatim_quote.trim()) {
        throw new Error("Verbatim quote is required.");
      }
      const asset = assets.find((a) => a.id === inp.asset_id)!;
      const col = collections.find((c) => c.id === asset.collection_id)!;
      const src = sources.find((s) => s.id === col.source_id)!;
      const id = nextId++;
      items.push({
        id,
        asset_id: asset.id,
        asset_title: asset.title,
        asset_type: asset.asset_type,
        asset_rel_path: asset.rel_path,
        collection_id: col.id,
        collection_title: col.title,
        source_id: src.id,
        source_slug: src.slug,
        source_name: src.name,
        verifier_org: src.verifier_org,
        trust_tier: src.trust_tier,
        license: src.license,
        origin_url: src.origin_url,
        domain_tag: src.domain_tag,
        item_type: inp.item_type,
        prompt: inp.prompt,
        answer: inp.answer,
        locator_json: inp.locator_json,
        verbatim_quote: inp.verbatim_quote,
        origin: inp.origin ?? "human",
        verify_status: inp.verify_status ?? "verified",
        flag_reason: null,
        created_at: now,
        updated_at: now,
        due_at: now,
        last_reviewed_at: null,
        stability: 0,
        difficulty: 0,
        reps: 0,
        lapses: 0,
        state: 0,
        is_leech: false,
        previews: makePreviews(),
      });
      recalcCounts();
      return id as T;
    }
    case "update_learning_item": {
      const inp = args.input as UpdateItemInput;
      const item = items.find((i) => i.id === inp.id);
      if (item) {
        item.item_type = inp.item_type;
        item.prompt = inp.prompt;
        item.answer = inp.answer;
        item.locator_json = inp.locator_json;
        item.verbatim_quote = inp.verbatim_quote;
        if (inp.verify_status) {
          item.verify_status = inp.verify_status;
          if (inp.verify_status === "verified") item.flag_reason = null;
        }
        if (inp.clear_leech) {
          item.is_leech = false;
          item.lapses = 0;
        }
        item.updated_at = now;
      }
      return undefined as T;
    }
    case "delete_learning_item": {
      const idx = items.findIndex((i) => i.id === args.itemId);
      if (idx >= 0) items.splice(idx, 1);
      recalcCounts();
      return undefined as T;
    }
    case "list_items": {
      const status = args.statusFilter as string | null;
      const domain = args.domainFilter as string | null;
      const sid = args.sourceIdFilter as number | null;
      const q = String(args.search ?? "").trim().toLowerCase();
      return items.filter((i) => {
        if (status === "leech" && !i.is_leech) return false;
        if (
          status &&
          ["verified", "flagged", "draft"].includes(status) &&
          i.verify_status !== status
        )
          return false;
        if (domain && i.domain_tag !== domain) return false;
        if (sid && i.source_id !== sid) return false;
        if (
          q &&
          !`${i.prompt} ${i.answer} ${i.verbatim_quote} ${i.source_name}`
            .toLowerCase()
            .includes(q)
        )
          return false;
        return true;
      }) as T;
    }
    case "search_fts": {
      const q = String(args.query ?? "").trim().toLowerCase();
      if (!q) return [] as T;
      const docHits: FtsSearchHit[] = [];
      for (const a of assets) {
        const text = STARTER_DOCS[a.rel_path] ?? "";
        const src = sources.find((s) => s.id === a.source_id)!;
        if (`${a.title} ${text}`.toLowerCase().includes(q)) {
          docHits.push({
            asset_id: a.id,
            title: a.title,
            locator: '{"section":"Overview"}',
            snippet: text.slice(0, 220).replace(/\n+/g, " "),
            source_name: src.name,
            verifier_org: src.verifier_org,
            collection_title: a.collection_title,
            domain_tag: src.domain_tag,
            asset_type: a.asset_type,
          });
        }
      }
      return docHits as T;
    }
    case "list_catalog_channels": {
      const defs = [
        {
          id: "owasp-top10",
          title: "OWASP Top 10:2021",
          source_slug: "owasp",
          collection_title: "OWASP Top 10:2021",
          verifier_org: "OWASP Foundation",
          license: "CC BY-SA 4.0",
          domain_tag: "cybersecurity",
          description: "Standard awareness document covering the ten most critical web application security risks (A01–A10).",
          kind: "github_tree",
          approx_chapters: "~14 chapters",
        },
        {
          id: "owasp-api-top10",
          title: "OWASP API Security Top 10 (2023)",
          source_slug: "owasp",
          collection_title: "OWASP API Security Top 10 (2023)",
          verifier_org: "OWASP Foundation",
          license: "CC BY-SA 4.0",
          domain_tag: "cybersecurity",
          description: "Top 10 API-specific risks including BOLA, broken authentication, SSRF, and unsafe API consumption.",
          kind: "github_tree",
          approx_chapters: "~16 chapters",
        },
        {
          id: "owasp-asvs",
          title: "OWASP ASVS 5.0",
          source_slug: "owasp",
          collection_title: "OWASP ASVS 5.0",
          verifier_org: "OWASP Foundation",
          license: "CC BY-SA 4.0",
          domain_tag: "cybersecurity",
          description: "Application Security Verification Standard — architectural, authentication, crypto, and session requirements.",
          kind: "github_tree",
          approx_chapters: "~26 chapters",
        },
        {
          id: "owasp-cheatsheets",
          title: "OWASP Cheat Sheet Series",
          source_slug: "owasp",
          collection_title: "OWASP Cheat Sheet Series",
          verifier_org: "OWASP Foundation",
          license: "CC BY-SA 4.0",
          domain_tag: "cybersecurity",
          description: "Concise, actionable application security guides (Access Control, SQLi, XSS, Auth, Session, CSRF, Docker, K8s).",
          kind: "github_tree",
          approx_chapters: "~110 guides",
        },
        {
          id: "owasp-wstg",
          title: "OWASP Web Security Testing Guide",
          source_slug: "owasp",
          collection_title: "OWASP WSTG",
          verifier_org: "OWASP Foundation",
          license: "CC BY-SA 4.0",
          domain_tag: "cybersecurity",
          description: "Comprehensive penetration testing methodology for web apps: recon, auth, authz, injection, API, and logic testing.",
          kind: "github_tree",
          approx_chapters: "~115 guides",
        },
        {
          id: "rust-book",
          title: "The Rust Programming Language",
          source_slug: "rust-book",
          collection_title: "The Rust Programming Language",
          verifier_org: "The Rust Project",
          license: "Apache-2.0 / MIT",
          domain_tag: "stem",
          description: "Official book chapters covering ownership, borrowing, error handling, concurrency, and memory safety.",
          kind: "github_tree",
          approx_chapters: "~100 chapters",
        },
        {
          id: "rust-by-example",
          title: "Rust by Example",
          source_slug: "rust-book",
          collection_title: "Rust by Example",
          verifier_org: "The Rust Project",
          license: "Apache-2.0 / MIT",
          domain_tag: "stem",
          description: "Hands-on runnable examples covering Rust syntax, types, traits, lifetimes, error handling, and stdlib.",
          kind: "github_tree",
          approx_chapters: "~180 pages",
        },
      ];
      return defs.map((d) => {
        const matched = assets.filter((a) => a.collection_title === d.collection_title);
        return {
          ...d,
          saved_count: matched.length,
          first_asset_id: matched[0]?.id ?? null,
        };
      }) as T;
    }
    case "download_full_course": {
      const chId = String(args.channelId ?? "owasp-cheatsheets");
      const src = sources.find((s) => s.slug === "owasp")!;
      const colTitle =
        chId === "owasp-top10"
          ? "OWASP Top 10:2021"
          : chId === "owasp-api-top10"
            ? "OWASP API Security Top 10 (2023)"
            : "OWASP Cheat Sheet Series";
      let col = collections.find((c) => c.title === colTitle);
      if (!col) {
        col = {
          id: nextId++,
          source_id: src.id,
          source_name: src.name,
          title: colTitle,
          external_id: null,
          version_label: "Saved Offline",
          local_root_path: null,
          asset_count: 0,
        };
        collections.push(col);
      }
      const chapters = [
        { title: "01 Introduction & Overview", file: "01_intro.md" },
        { title: "02 Access Control & Authorization", file: "02_access_control.md" },
        { title: "03 Authentication & Session Security", file: "03_authentication.md" },
      ];
      const asset_ids: number[] = [];
      let imported = 0;
      let skipped_duplicates = 0;
      for (const ch of chapters) {
        const rel = `media/owasp/${col.id}/${ch.file}`;
        if (assets.some((a) => a.rel_path === rel)) {
          skipped_duplicates += 1;
          continue;
        }
        const id = nextId++;
        STARTER_DOCS[rel] = `# ${colTitle} — ${ch.title}\n\n## Summary\n\nSaved offline locally for zero-internet study. Verify authorization server-side on every request and enforce least privilege.`;
        assets.push({
          id,
          collection_id: col.id,
          collection_title: col.title,
          source_id: src.id,
          source_name: src.name,
          title: ch.title,
          asset_type: "markdown",
          rel_path: rel,
          checksum_sha256: "preview000000000000000000000000000000000000000000000000000000000",
          meta_json: JSON.stringify({ size_bytes: 12400 }),
        });
        asset_ids.push(id);
        imported += 1;
      }
      recalcCounts();
      return { imported, skipped_duplicates, skipped_unsupported: 0, asset_ids } as T;
    }
    case "fetch_channel_entries": {
      const ch = String(args.channelId ?? "");
      if (ch === "rust-book") {
        return [
          {
            id: "rust-book:ch04-01-what-is-ownership.md",
            title: "ch04 01 what is ownership",
            filename: "ch04-01-what-is-ownership.md",
            asset_type: "markdown",
            download_url: "https://raw.githubusercontent.com/rust-lang/book/main/src/ch04-01-what-is-ownership.md",
            size_bytes: 18240,
            channel_id: ch,
          },
        ] as T;
      }
      return [
        {
          id: `${ch}:Access_Control_Cheat_Sheet.md`,
          title: "Access Control",
          filename: "Access_Control_Cheat_Sheet.md",
          asset_type: "markdown",
          download_url: "https://raw.githubusercontent.com/OWASP/CheatSheetSeries/master/cheatsheets/Access_Control_Cheat_Sheet.md",
          size_bytes: 14200,
          channel_id: ch,
        },
        {
          id: `${ch}:SQL_Injection_Prevention_Cheat_Sheet.md`,
          title: "SQL Injection Prevention",
          filename: "SQL_Injection_Prevention_Cheat_Sheet.md",
          asset_type: "markdown",
          download_url: "https://raw.githubusercontent.com/OWASP/CheatSheetSeries/master/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.md",
          size_bytes: 16480,
          channel_id: ch,
        },
        {
          id: `${ch}:Authentication_Cheat_Sheet.md`,
          title: "Authentication",
          filename: "Authentication_Cheat_Sheet.md",
          asset_type: "markdown",
          download_url: "https://raw.githubusercontent.com/OWASP/CheatSheetSeries/master/cheatsheets/Authentication_Cheat_Sheet.md",
          size_bytes: 21050,
          channel_id: ch,
        },
      ] as T;
    }
    case "download_catalog_entries": {
      const entries = (args.entries as Array<{ id: string; title: string; filename: string; channel_id: string }>) ?? [];
      const src = sources.find((s) => s.slug === "owasp")!;
      let col = collections.find((c) => c.title === "OWASP Cheat Sheet Series");
      if (!col) {
        col = {
          id: nextId++,
          source_id: src.id,
          source_name: src.name,
          title: "OWASP Cheat Sheet Series",
          external_id: null,
          version_label: "Official Online Sync",
          local_root_path: null,
          asset_count: 0,
        };
        collections.push(col);
      }
      const asset_ids: number[] = [];
      let imported = 0;
      let skipped_duplicates = 0;
      for (const e of entries) {
        const rel = `media/owasp/${col.id}/${e.filename}`;
        if (assets.some((a) => a.rel_path === rel)) {
          skipped_duplicates += 1;
          continue;
        }
        const id = nextId++;
        STARTER_DOCS[rel] = `# ${e.title}\n\n## Overview\n\nOfficial preview sample downloaded from OWASP Cheat Sheet Series. Use parameterized queries, enforce least privilege, and validate authorization server-side on every request.`;
        assets.push({
          id,
          collection_id: col.id,
          collection_title: col.title,
          source_id: src.id,
          source_name: src.name,
          title: e.title,
          asset_type: "markdown",
          rel_path: rel,
          checksum_sha256: "preview000000000000000000000000000000000000000000000000000000000",
          meta_json: JSON.stringify({ size_bytes: 14200 }),
        });
        asset_ids.push(id);
        imported += 1;
      }
      recalcCounts();
      return { imported, skipped_duplicates, skipped_unsupported: 0, asset_ids } as T;
    }
    case "search_open_textbooks":
      return [
        {
          id: "preview-1",
          title: "Computer Security: Principles and Practice (Sample)",
          authors: "Open Textbook Contributor",
          license: "CC BY 4.0",
          subjects: "Computer Science",
          url: "https://open.umn.edu/opentextbooks/",
          pdf_url: null,
          description: "Browser preview sample — desktop app queries the live University of Minnesota Open Textbook Library API.",
        },
      ] as T;
    case "detect_coding_runtimes":
      return {
        python: "Python 3.11",
        node: "Node v22",
        rustc: "rustc 1.101",
      } as T;
    case "seed_coding_labs": {
      if (codingTasks.length > 0) return 0 as T;
      codingTasks.push(
        {
          id: 901,
          asset_id: 901,
          slug: "owasp-path-traversal-guard",
          title: "Path Traversal Guard (safe_join)",
          domain_tag: "cybersecurity",
          language: "python",
          difficulty: "intermediate",
          prompt_md: "# Path Traversal Guard\n\nImplement `safe_join(base_dir: str, user_path: str) -> str` so untrusted relative paths can never escape `base_dir`.\n\n- Reject `..`, null bytes, and absolute paths with `ValueError`.",
          starter_code: "import os\n\ndef safe_join(base_dir: str, user_path: str) -> str:\n    if not user_path or '\\x00' in user_path or os.path.isabs(user_path):\n        raise ValueError('Invalid path')\n    root = os.path.realpath(base_dir)\n    target = os.path.realpath(os.path.join(root, user_path))\n    if os.path.commonpath([root, target]) != root:\n        raise ValueError('Path traversal blocked')\n    return target\n",
          test_harness: "# 6 OWASP path traversal assertions",
          reference_source: "OWASP Foundation — Path Traversal Prevention",
          license: "CC BY-SA 4.0",
          origin_url: "https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html",
          attempts_count: 0,
          passed_count: 0,
          last_passed: false,
        },
        {
          id: 902,
          asset_id: 902,
          slug: "exercism-two-fer",
          title: "Two Fer",
          domain_tag: "stem",
          language: "javascript",
          difficulty: "beginner",
          prompt_md: "# Two Fer\n\nReturn `One for <name>, one for me.` defaulting to `\"you\"`.",
          starter_code: "export function twoFer(name) {\n  return `One for ${name || 'you'}, one for me.`;\n}\n",
          test_harness: "// 4 Exercism tests",
          reference_source: "Exercism — problem-specifications (MIT)",
          license: "MIT License",
          origin_url: "https://github.com/exercism/problem-specifications/tree/main/exercises/two-fer",
          attempts_count: 0,
          passed_count: 0,
          last_passed: false,
        },
        {
          id: 903,
          asset_id: 903,
          slug: "rust-safe-header-parser",
          title: "Safe HTTP Header Parser",
          domain_tag: "cybersecurity",
          language: "rust",
          difficulty: "intermediate",
          prompt_md: "# Safe HTTP Header Parser\n\nImplement `fn parse_header(line: &str) -> Option<(&str, &str)>` splitting on the first `:` without panicking.",
          starter_code: "fn parse_header(line: &str) -> Option<(&str, &str)> {\n    let (k, v) = line.split_once(':')?;\n    let (k, v) = (k.trim(), v.trim());\n    if k.is_empty() || v.is_empty() { None } else { Some((k, v)) }\n}\n",
          test_harness: "// 5 Rust slice safety tests",
          reference_source: "The Rust Project — The Rust Programming Language",
          license: "Apache-2.0 / MIT",
          origin_url: "https://doc.rust-lang.org/book/ch04-03-slices.html",
          attempts_count: 0,
          passed_count: 0,
          last_passed: false,
        },
      );
      return codingTasks.length as T;
    }
    case "list_coding_tasks": {
      const df = args.domainFilter as string | null;
      const lf = args.languageFilter as string | null;
      return codingTasks.filter(
        (t) => (!df || t.domain_tag === df) && (!lf || t.language === lf),
      ) as T;
    }
    case "run_coding_task": {
      const tid = args.taskId as number;
      const task = codingTasks.find((t) => t.id === tid);
      if (task) {
        task.attempts_count += 1;
        task.passed_count += 1;
        task.last_passed = true;
      }
      const res: RunOutcome = {
        passed: true,
        timed_out: false,
        exit_code: 0,
        stdout: "PASS: Simulated browser preview check (real subprocess runner runs inside desktop app).",
        stderr: "",
        duration_ms: 42,
        runtime_used: "preview",
      };
      return res as T;
    }
    case "seed_cybersec_starter":
      return seedStarter() as T;
    case "set_asset_completed": {
      const aid = args.assetId as number;
      if (args.completed) completedAssets.add(aid);
      else completedAssets.delete(aid);
      return undefined as T;
    }
    case "list_roles_detailed":
      return buildMockRoles() as T;
    case "create_role": {
      const inp = args.input as CreateRoleInput;
      const id = nextId++;
      customRoles.push({
        id,
        slug: inp.name.toLowerCase().replace(/\s+/g, "-"),
        name: inp.name,
        domain_tag: inp.domain_tag,
        description: inp.description,
        is_builtin: false,
        readiness_pct: 0,
        skills_total: 0,
        skills_mastered: 0,
        skills_covered: 0,
        skills_gap: 0,
        skills: [],
      });
      return id as T;
    }
    case "delete_role": {
      const rid = args.roleId as number;
      const idx = customRoles.findIndex((r) => r.id === rid);
      if (idx >= 0) customRoles.splice(idx, 1);
      return undefined as T;
    }
    case "create_role_skill": {
      const inp = args.input as CreateRoleSkillInput;
      const role = customRoles.find((r) => r.id === inp.role_id);
      const id = nextId++;
      if (role) {
        role.skills.push({
          id,
          role_id: role.id,
          slug: inp.name.toLowerCase().replace(/\s+/g, "-"),
          name: inp.name,
          description: inp.description,
          target_level: inp.target_level ?? 10,
          current_level: 0,
          weight_read: inp.weight_read ?? 2,
          weight_retain: inp.weight_retain ?? 3,
          weight_prove: inp.weight_prove ?? 5,
          read_score: 0,
          retain_score: 0,
          prove_score: 0,
          stage: "gap",
          coverage_status: "gap",
          is_rusty: false,
          assets_total: 0,
          assets_completed: 0,
          read_target: 0,
          cards_total: 0,
          avg_stability_days: 0,
          avg_retrievability_pct: 0,
          coding_total: 0,
          coding_passed: 0,
          proofs_completed: 0,
          prove_target: 2,
          matched_assets: [],
          matched_coding: [],
          evidences: [],
          recommended_sources: [],
        });
        role.skills_total = role.skills.length;
        role.skills_gap = role.skills.length;
      }
      return id as T;
    }
    case "delete_role_skill":
      return undefined as T;
    case "link_skill_target":
    case "unlink_skill_target":
    case "delete_skill_evidence":
      return undefined as T;
    case "add_skill_evidence": {
      const inp = args.input as AddSkillEvidenceInput;
      if (inp.notes.trim().length < 20) {
        throw new Error("Add at least 20 characters of concrete notes/findings so this proof is meaningful.");
      }
      return nextId++ as T;
    }
    case "generate_ai_drafts":
      return { created_drafts: 0, rejected_ungrounded: 0, created_ids: [] } as T;
    case "download_custom_github_repo":
      return { imported: 0, skipped_duplicates: 0, skipped_unsupported: 0, asset_ids: [] } as T;
    case "download_open_textbook_pdf":
      return (nextId++) as T;
    case "search_wikimedia_topics":
      return [
        {
          site: (args.site as string) ?? "wikibooks",
          lang: (args.lang as string) ?? "en",
          title: (args.query as string) || "Cryptography",
          snippet: "Browser preview sample — desktop app searches live Wikipedia & Wikibooks official APIs.",
          page_url: "https://en.wikibooks.org/wiki/Cryptography",
        },
      ] as T;
    case "save_wikimedia_offline":
      return { imported: 0, skipped_duplicates: 0, skipped_unsupported: 0, asset_ids: [] } as T;
    case "refresh_wikimedia_asset":
      throw new Error("Refreshing Wikimedia formatting is only available in the desktop app.");
    case "preview_wikimedia_topic":
      return {
        title: (args.title as string) || "Preview",
        page_url: "https://en.wikibooks.org/wiki/Cryptography",
        markdown_excerpt: `# ${(args.title as string) || "Sample Topic"}\n\n## Overview\n\nThis is a browser preview excerpt. Desktop mode fetches the live Markdown excerpt directly from Wikimedia.`,
        chapters: ["Cryptography", "Cryptography/AES", "Cryptography/RSA"],
      } as T;
    case "preview_catalog_entry":
      return "# Sample Chapter Preview\n\nThis is a live excerpt preview before saving offline." as T;
    case "preview_custom_github_repo":
      return {
        owner: "example",
        repo: "docs",
        branch: "main",
        entries: [],
      } as T;
    case "list_asset_translation_langs":
      return [] as T;
    case "get_cached_translation":
      return null as T;
    case "translate_asset_sentences": {
      const aid = args.assetId as number;
      const src = (args.sourceLang as string) ?? "en";
      const tgt = (args.targetLang as string) ?? "id";
      const sents = (args.sentences as string[]) ?? [];
      const pairs: Record<string, string> = {};
      for (const s of sents) pairs[s] = `[${tgt}] ${s}`;
      return {
        asset_id: aid,
        target_lang: tgt,
        source_lang: src,
        provider: "preview",
        pairs,
        cached_count: 0,
        translated_count: sents.length,
        total_requested: sents.length,
        warning: null,
      } as T;
    }
    case "explain_sentence":
      return {
        original: (args.original as string) ?? "",
        translated: (args.translated as string) ?? "",
        target_lang: (args.targetLang as string) ?? "id",
        provider: "preview-glossary",
        summary: "Preview explanation — desktop app uses the built-in offline glossary and optional local Ollama.",
        terms: [],
      } as T;
    case "list_study_schedules":
      return [...mockSchedules] as T;
    case "create_study_schedule": {
      const input = args.input as CreateScheduleInput;
      const id = nextId++;
      mockSchedules.push({
        id,
        title: input.title,
        recurrence: input.recurrence,
        days_mask: input.days_mask,
        one_time_date: input.one_time_date,
        start_time: input.start_time,
        end_time: input.end_time,
        target_kind: input.target_kind,
        target_id: input.target_id,
        target_label: input.target_kind === "review" ? "FSRS Review Queue" : "Focused Study",
        target_count: input.target_count,
        unlock_mode: input.unlock_mode,
        min_active_minutes: input.min_active_minutes,
        enabled: true,
        created_at: new Date().toISOString(),
      });
      return id as T;
    }
    case "toggle_study_schedule": {
      const sid = args.scheduleId as number;
      const enabled = args.enabled as boolean;
      const s = mockSchedules.find((x) => x.id === sid);
      if (s) s.enabled = enabled;
      return undefined as T;
    }
    case "delete_study_schedule": {
      const sid = args.scheduleId as number;
      const idx = mockSchedules.findIndex((x) => x.id === sid);
      if (idx >= 0) mockSchedules.splice(idx, 1);
      return undefined as T;
    }
    case "list_focus_history":
      return [...mockFocusHistory] as T;
    case "start_schedule_focus_session": {
      const sid = args.scheduleId as number;
      const s = mockSchedules.find((x) => x.id === sid);
      if (!s) throw new Error("Schedule not found");
      const now = Date.now();
      mockActiveFocus = {
        id: nextId++,
        schedule_id: s.id,
        title: s.title,
        target_kind: s.target_kind,
        target_id: s.target_id,
        target_label: s.target_label,
        initial_asset_id: s.target_kind === "asset" ? s.target_id : null,
        target_count: s.target_count,
        unlock_mode: s.unlock_mode,
        planned_duration_secs: 1800,
        min_active_secs: s.unlock_mode === "time" ? 0 : Math.max(1, s.min_active_minutes) * 60,
        started_at: new Date(now).toISOString(),
        ends_at: s.unlock_mode === "goal" ? null : new Date(now + 1800_000).toISOString(),
        active_secs: 0,
        escape_attempts: 0,
        progress: {
          goal_met: false,
          time_met: false,
          can_unlock: false,
          remaining_secs: 1800,
          active_secs: 0,
          min_active_secs: Math.max(1, s.min_active_minutes) * 60,
          min_active_met: false,
          current_units: 0,
          required_units: s.target_count,
        },
      };
      return mockActiveFocus as T;
    }
    case "start_adhoc_focus_session": {
      const input = args.input as StartAdhocSessionInput;
      const now = Date.now();
      const planned = Math.max(1, input.duration_minutes) * 60;
      const minActive = input.unlock_mode === "time" ? 0 : Math.max(1, input.min_active_minutes) * 60;
      mockActiveFocus = {
        id: nextId++,
        schedule_id: null,
        title: input.title,
        target_kind: input.target_kind,
        target_id: input.target_id,
        target_label: input.target_kind === "review" ? "FSRS Review Queue" : "Focused Study",
        initial_asset_id: input.target_kind === "asset" ? input.target_id : null,
        target_count: input.target_count,
        unlock_mode: input.unlock_mode,
        planned_duration_secs: planned,
        min_active_secs: minActive,
        started_at: new Date(now).toISOString(),
        ends_at: input.unlock_mode === "goal" ? null : new Date(now + planned * 1000).toISOString(),
        active_secs: 0,
        escape_attempts: 0,
        progress: {
          goal_met: false,
          time_met: false,
          can_unlock: false,
          remaining_secs: planned,
          active_secs: 0,
          min_active_secs: minActive,
          min_active_met: minActive === 0,
          current_units: 0,
          required_units: input.target_count,
        },
      };
      return mockActiveFocus as T;
    }
    case "tick_focus_scheduler": {
      if (mockActiveFocus) {
        mockActiveFocus.active_secs += 2;
        mockActiveFocus.progress.active_secs = mockActiveFocus.active_secs;
        mockActiveFocus.progress.min_active_met =
          mockActiveFocus.active_secs >= mockActiveFocus.min_active_secs;
        mockActiveFocus.progress.remaining_secs = Math.max(
          0,
          mockActiveFocus.progress.remaining_secs - 2,
        );
      }
      return {
        active_session: mockActiveFocus,
        upcoming_alert: null,
        auto_started: false,
        auto_unlocked: false,
      } as T;
    }
    case "emergency_unlock_focus_session": {
      const reason = String(args.reason ?? "").trim();
      if (reason.length < 15) throw new Error("Emergency reason must be at least 15 characters.");
      const prev = mockActiveFocus;
      mockActiveFocus = null;
      const hist: FocusSessionHistoryRecord = {
        id: prev?.id ?? nextId++,
        title: prev?.title ?? "Session",
        target_kind: prev?.target_kind ?? "review",
        target_label: prev?.target_label ?? "FSRS Review Queue",
        unlock_mode: prev?.unlock_mode ?? "both",
        started_at: prev?.started_at ?? new Date().toISOString(),
        ended_at: new Date().toISOString(),
        status: "broken",
        active_secs: prev?.active_secs ?? 0,
        escape_attempts: prev?.escape_attempts ?? 0,
        break_reason: reason,
      };
      mockFocusHistory.unshift(hist);
      return hist as T;
    }
    default:
      throw new Error(`Unknown command: ${cmd}`);
  }
}
