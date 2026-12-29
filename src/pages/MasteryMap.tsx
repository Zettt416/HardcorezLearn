import { useEffect, useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { domainLabel, formatCardsCount } from "../i18n";
import type {
  AssetDetail,
  CodingTaskRecord,
  Language,
  MasteryReport,
  RoleDetail,
  RoleSkillStatus,
  RubricItem,
  SkillStage,
} from "../types";
import {
  AlertIcon,
  ArrowUpRightIcon,
  BookIcon,
  CheckIcon,
  CodeIcon,
  PlusIcon,
} from "../components/Icons";

interface MasteryMapProps {
  dict: TranslationDict;
  lang: Language;
  onGoReview: () => void;
  onGoCoding: () => void;
  onOpenAsset: (assetId: number, locatorJson?: string) => void;
  onOpenCodingTask: (taskId: number) => void;
  onOpenCatalog: () => void;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

type MasteryTab = "roles" | "stats";

function stageLabel(dict: TranslationDict, stage: SkillStage): string {
  switch (stage) {
    case "gap":
      return dict.mastery.stageGap;
    case "exposure":
      return dict.mastery.stageExposure;
    case "theory":
      return dict.mastery.stageTheory;
    case "practicing":
      return dict.mastery.stagePracticing;
    case "mastered":
      return dict.mastery.stageMastered;
    default:
      return dict.mastery.stageNotStarted;
  }
}

function stageBadgeClass(stage: SkillStage): string {
  switch (stage) {
    case "mastered":
      return "badge-tier1";
    case "gap":
      return "badge-warn";
    case "practicing":
      return "badge-info";
    default:
      return "";
  }
}

function defaultRubric(lang: Language): RubricItem[] {
  if (lang === "id") {
    return [
      { label: "Konsep & langkah inti akurat sesuai referensi", met: false },
      { label: "Menangani kasus batas / salah kaprah umum", met: false },
      { label: "Ada artefak kerja nyata (catatan, kode, RPP, atau laporan)", met: false },
    ];
  }
  return [
    { label: "Core concept & method match verified reference", met: false },
    { label: "Handles edge cases or common real-world pitfalls", met: false },
    { label: "Backed by a concrete artifact (code, notes, plan, or report)", met: false },
  ];
}

export function MasteryMap({
  dict,
  lang,
  onGoReview,
  onGoCoding,
  onOpenAsset,
  onOpenCodingTask,
  onOpenCatalog,
  notify,
}: MasteryMapProps) {
  const [tab, setTab] = useState<MasteryTab>("roles");
  const [roles, setRoles] = useState<RoleDetail[]>([]);
  const [report, setReport] = useState<MasteryReport | null>(null);
  const [allAssets, setAllAssets] = useState<AssetDetail[]>([]);
  const [allCodingTasks, setAllCodingTasks] = useState<CodingTaskRecord[]>([]);
  const [selectedRoleId, setSelectedRoleId] = useState<number | null>(null);
  const [selectedSkillId, setSelectedSkillId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);

  // Create Role form
  const [showRoleForm, setShowRoleForm] = useState(false);
  const [newRoleName, setNewRoleName] = useState("");
  const [newRoleDomain, setNewRoleDomain] = useState("cybersecurity");
  const [newRoleDesc, setNewRoleDesc] = useState("");

  // Create Skill form
  const [showSkillForm, setShowSkillForm] = useState(false);
  const [newSkillName, setNewSkillName] = useState("");
  const [newSkillDesc, setNewSkillDesc] = useState("");
  const [newSkillTarget, setNewSkillTarget] = useState(10);
  const [newSkillWRead, setNewSkillWRead] = useState(2);
  const [newSkillWRetain, setNewSkillWRetain] = useState(3);
  const [newSkillWProve, setNewSkillWProve] = useState(5);
  const [newSkillKeywords, setNewSkillKeywords] = useState("");

  // Link asset / coding lab
  const [assetToLink, setAssetToLink] = useState<string>("");
  const [labToLink, setLabToLink] = useState<string>("");

  // Log proof form
  const [showProofForm, setShowProofForm] = useState(false);
  const [proofType, setProofType] = useState<"rubric_artifact" | "external_proof">("rubric_artifact");
  const [proofTitle, setProofTitle] = useState("");
  const [proofRef, setProofRef] = useState("");
  const [proofNotes, setProofNotes] = useState("");
  const [rubric, setRubric] = useState<RubricItem[]>(() => defaultRubric(lang));

  async function refreshAll(preferredRoleId?: number, preferredSkillId?: number) {
    try {
      const [rList, rep, assets, coding] = await Promise.all([
        api.listRolesDetailed(),
        api.getMasteryReport(),
        api.listAssetsDetailed(),
        api.listCodingTasks(),
      ]);
      setRoles(rList);
      setReport(rep);
      setAllAssets(assets.filter((a) => a.asset_type !== "coding_task"));
      setAllCodingTasks(coding);

      const nextRole =
        rList.find((r) => r.id === (preferredRoleId ?? selectedRoleId)) ??
        rList[0] ??
        null;
      setSelectedRoleId(nextRole?.id ?? null);

      const nextSkill =
        nextRole?.skills.find(
          (s) => s.id === (preferredSkillId ?? selectedSkillId),
        ) ??
        nextRole?.skills[0] ??
        null;
      setSelectedSkillId(nextSkill?.id ?? null);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void refreshAll();
  }, []);

  useEffect(() => {
    setRubric(defaultRubric(lang));
  }, [lang]);

  const activeRole = roles.find((r) => r.id === selectedRoleId) ?? null;
  const activeSkill: RoleSkillStatus | null =
    activeRole?.skills.find((s) => s.id === selectedSkillId) ??
    activeRole?.skills[0] ??
    null;

  async function handleCreateRole() {
    if (!newRoleName.trim()) {
      notify("error", dict.mastery.roleNameLabel);
      return;
    }
    try {
      const rid = await api.createRole({
        name: newRoleName.trim(),
        domain_tag: newRoleDomain,
        description: newRoleDesc.trim(),
      });
      setNewRoleName("");
      setNewRoleDesc("");
      setShowRoleForm(false);
      notify("success", dict.mastery.roleCreated);
      await refreshAll(rid);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleDeleteRole(roleId: number) {
    try {
      await api.deleteRole(roleId);
      notify("success", dict.mastery.roleDeleted);
      await refreshAll();
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleCreateSkill() {
    if (!activeRole || !newSkillName.trim()) return;
    try {
      const keywords = newSkillKeywords
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      const sid = await api.createRoleSkill({
        role_id: activeRole.id,
        name: newSkillName.trim(),
        description: newSkillDesc.trim(),
        target_level: Number(newSkillTarget) || 10,
        weight_read: Number(newSkillWRead),
        weight_retain: Number(newSkillWRetain),
        weight_prove: Number(newSkillWProve),
        match_patterns: keywords,
      });
      setNewSkillName("");
      setNewSkillDesc("");
      setNewSkillKeywords("");
      setShowSkillForm(false);
      notify("success", dict.mastery.skillCreated);
      await refreshAll(activeRole.id, sid);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleDeleteSkill(skillId: number) {
    if (!activeRole) return;
    try {
      await api.deleteRoleSkill(skillId);
      notify("success", dict.mastery.skillDeleted);
      await refreshAll(activeRole.id);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleLinkAsset() {
    if (!activeSkill || !assetToLink) return;
    try {
      await api.linkSkillTarget(activeSkill.id, "asset", Number(assetToLink));
      setAssetToLink("");
      notify("success", dict.mastery.assetLinked);
      await refreshAll(activeRole?.id, activeSkill.id);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleUnlinkAsset(assetId: number) {
    if (!activeSkill) return;
    try {
      await api.unlinkSkillTarget(activeSkill.id, "asset", assetId);
      await refreshAll(activeRole?.id, activeSkill.id);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleLinkLab() {
    if (!activeSkill || !labToLink) return;
    try {
      await api.linkSkillTarget(activeSkill.id, "coding_task", Number(labToLink));
      setLabToLink("");
      notify("success", dict.mastery.assetLinked);
      await refreshAll(activeRole?.id, activeSkill.id);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleUnlinkLab(taskId: number) {
    if (!activeSkill) return;
    try {
      await api.unlinkSkillTarget(activeSkill.id, "coding_task", taskId);
      await refreshAll(activeRole?.id, activeSkill.id);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleSaveProof() {
    if (!activeSkill) return;
    try {
      await api.addSkillEvidence({
        skill_id: activeSkill.id,
        evidence_type: proofType,
        title: proofTitle.trim(),
        notes: proofNotes.trim(),
        artifact_ref: proofRef.trim() || null,
        rubric: proofType === "rubric_artifact" ? rubric : [],
      });
      setProofTitle("");
      setProofRef("");
      setProofNotes("");
      setRubric(defaultRubric(lang));
      setShowProofForm(false);
      notify("success", dict.mastery.proofSaved);
      await refreshAll(activeRole?.id, activeSkill.id);
    } catch (e) {
      notify("error", String(e));
    }
  }

  if (loading || !report) {
    return (
      <div class="stack-md">
        <div class="page-title-block">
          <h1 class="page-title">{dict.mastery.heading}</h1>
          <p class="page-subtitle">{dict.mastery.subtitle}</p>
        </div>
        <div class="sheet">{dict.common.loading}</div>
      </div>
    );
  }

  const isStatsEmpty =
    report.total_verified_cards === 0 && report.coding_tasks_total === 0;

  return (
    <div class="stack-md">
      <div class="page-header">
        <div class="page-title-block">
          <h1 class="page-title">{dict.mastery.heading}</h1>
          <p class="page-subtitle">{dict.mastery.subtitle}</p>
        </div>
        <div class="pill-group" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={tab === "roles"}
            class={`pill ${tab === "roles" ? "active" : ""}`}
            onClick={() => setTab("roles")}
          >
            {dict.mastery.tabRoleTracks}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "stats"}
            class={`pill ${tab === "stats" ? "active" : ""}`}
            onClick={() => setTab("stats")}
          >
            {dict.mastery.tabDomainStats}
          </button>
        </div>
      </div>

      {tab === "roles" && (
        <div class="stack-md">
          <div class="filter-bar">
            <div class="pill-group">
              {roles.map((r) => (
                <button
                  key={r.id}
                  type="button"
                  class={`pill ${activeRole?.id === r.id ? "active" : ""}`}
                  onClick={() => {
                    setSelectedRoleId(r.id);
                    setSelectedSkillId(r.skills[0]?.id ?? null);
                    setShowSkillForm(false);
                    setShowProofForm(false);
                  }}
                >
                  {r.name}
                </button>
              ))}
            </div>
            <button
              type="button"
              class="btn btn-sm"
              style={{ marginLeft: "auto" }}
              onClick={() => setShowRoleForm((v) => !v)}
            >
              <PlusIcon size={13} />
              {dict.mastery.newRoleBtn}
            </button>
          </div>

          {showRoleForm && (
            <div class="sheet stack-md">
              <div class="form-grid-2">
                <div class="field">
                  <label class="field-label">{dict.mastery.roleNameLabel}</label>
                  <input
                    class="input"
                    placeholder={dict.mastery.roleNamePlaceholder}
                    value={newRoleName}
                    onInput={(e) => setNewRoleName((e.target as HTMLInputElement).value)}
                  />
                </div>
                <div class="field">
                  <label class="field-label">{dict.settings.domainLabel}</label>
                  <input
                    class="input"
                    placeholder={dict.settings.domainPlaceholder}
                    value={newRoleDomain}
                    onInput={(e) => setNewRoleDomain((e.target as HTMLInputElement).value)}
                  />
                  <div class="row-wrap" style={{ gap: "6px" }}>
                    {[
                      { val: "cybersecurity", label: dict.domains.cybersecurity },
                      { val: "stem", label: dict.domains.stem },
                      { val: "language", label: dict.domains.language },
                      { val: "education", label: dict.domains.education },
                      { val: "other", label: dict.domains.other },
                    ].map((opt) => (
                      <button
                        key={opt.val}
                        type="button"
                        class="pill-mini"
                        onClick={() => setNewRoleDomain(opt.val)}
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>
              </div>
              <div class="field">
                <label class="field-label">{dict.mastery.roleDescLabel}</label>
                <textarea
                  class="textarea"
                  style={{ minHeight: "64px" }}
                  placeholder={dict.mastery.roleDescPlaceholder}
                  value={newRoleDesc}
                  onInput={(e) => setNewRoleDesc((e.target as HTMLTextAreaElement).value)}
                />
                <span class="field-help">{dict.mastery.descNoteOnly}</span>
              </div>
              <div class="row-wrap">
                <button type="button" class="btn btn-primary btn-sm" onClick={() => void handleCreateRole()}>
                  {dict.common.save}
                </button>
                <button type="button" class="btn btn-sm" onClick={() => setShowRoleForm(false)}>
                  {dict.common.cancel}
                </button>
              </div>
            </div>
          )}

          {activeRole && (
            <>
              <div class="sheet role-summary">
                <div class="stack-sm" style={{ flex: 1, minWidth: "240px" }}>
                  <div class="row-wrap">
                    <h2 class="empty-title">{activeRole.name}</h2>
                    <span class="badge">{domainLabel(dict, activeRole.domain_tag)}</span>
                  </div>
                  {activeRole.description && (
                    <p class="page-subtitle" style={{ maxWidth: "70ch" }}>
                      {activeRole.description}
                    </p>
                  )}
                </div>

                <div class="stack-sm" style={{ alignItems: "flex-end" }}>
                  <div class="stat-strip">
                    <span class="stat-pair">
                      <span class="stat-value accent">
                        {activeRole.readiness_pct.toFixed(0)}%
                      </span>
                      <span>{dict.mastery.readinessLabel}</span>
                    </span>
                    <span class="stat-pair">
                      <span class="stat-value">
                        {activeRole.skills_mastered}/{activeRole.skills_total}
                      </span>
                      <span>{dict.mastery.masteredShort}</span>
                    </span>
                    <span class="stat-pair">
                      <span class="stat-value">
                        {activeRole.skills_covered}/{activeRole.skills_total}
                      </span>
                      <span>{dict.mastery.coverageLabel}</span>
                    </span>
                    {activeRole.skills_gap > 0 && (
                      <span class="stat-pair">
                        <span class="stat-value warn">{activeRole.skills_gap}</span>
                        <span>{dict.mastery.gapsLabel}</span>
                      </span>
                    )}
                  </div>
                  <div class="row-wrap">
                    <button
                      type="button"
                      class="btn btn-primary btn-sm"
                      onClick={() => setShowSkillForm((v) => !v)}
                    >
                      <PlusIcon size={13} />
                      {dict.mastery.addSkillBtn}
                    </button>
                    {!activeRole.is_builtin && (
                      <button
                        type="button"
                        class="btn btn-danger btn-sm"
                        onClick={() => void handleDeleteRole(activeRole.id)}
                      >
                        {dict.mastery.deleteRoleBtn}
                      </button>
                    )}
                  </div>
                </div>
              </div>

              {showSkillForm && (
                <div class="sheet stack-md">
                  <div class="form-grid-2">
                    <div class="field">
                      <label class="field-label">{dict.mastery.skillNameLabel}</label>
                      <input
                        class="input"
                        placeholder={dict.mastery.skillNamePlaceholder}
                        value={newSkillName}
                        onInput={(e) => setNewSkillName((e.target as HTMLInputElement).value)}
                      />
                    </div>
                    <div class="field">
                      <label class="field-label">{dict.mastery.skillTargetLabel}</label>
                      <input
                        class="input tabular"
                        type="number"
                        min={1}
                        max={20}
                        value={newSkillTarget}
                        onInput={(e) =>
                          setNewSkillTarget(Number((e.target as HTMLInputElement).value) || 10)
                        }
                      />
                    </div>
                  </div>
                  <div class="field">
                    <label class="field-label">{dict.mastery.skillDescLabel}</label>
                    <textarea
                      class="textarea"
                      style={{ minHeight: "64px" }}
                      placeholder={dict.mastery.skillDescPlaceholder}
                      value={newSkillDesc}
                      onInput={(e) => setNewSkillDesc((e.target as HTMLTextAreaElement).value)}
                    />
                    <span class="field-help">{dict.mastery.descNoteOnly}</span>
                  </div>
                  <div class="form-grid-3">
                    <div class="field">
                      <label class="field-label">{dict.mastery.gateRead}</label>
                      <input
                        class="input tabular"
                        type="number"
                        min={0}
                        step={0.5}
                        value={newSkillWRead}
                        onInput={(e) => setNewSkillWRead(Number((e.target as HTMLInputElement).value))}
                      />
                    </div>
                    <div class="field">
                      <label class="field-label">{dict.mastery.gateRetain}</label>
                      <input
                        class="input tabular"
                        type="number"
                        min={0}
                        step={0.5}
                        value={newSkillWRetain}
                        onInput={(e) =>
                          setNewSkillWRetain(Number((e.target as HTMLInputElement).value))
                        }
                      />
                    </div>
                    <div class="field">
                      <label class="field-label">{dict.mastery.gateProve}</label>
                      <input
                        class="input tabular"
                        type="number"
                        min={0}
                        step={0.5}
                        value={newSkillWProve}
                        onInput={(e) => setNewSkillWProve(Number((e.target as HTMLInputElement).value))}
                      />
                    </div>
                  </div>
                  <div class="field">
                    <label class="field-label">{dict.mastery.skillKeywordsLabel}</label>
                    <input
                      class="input mono"
                      placeholder={dict.mastery.skillKeywordsPlaceholder}
                      value={newSkillKeywords}
                      onInput={(e) => setNewSkillKeywords((e.target as HTMLInputElement).value)}
                    />
                    <span class="field-help">{dict.mastery.keywordsHelp}</span>
                  </div>
                  <div class="row-wrap">
                    <button
                      type="button"
                      class="btn btn-primary btn-sm"
                      onClick={() => void handleCreateSkill()}
                    >
                      {dict.common.save}
                    </button>
                    <button type="button" class="btn btn-sm" onClick={() => setShowSkillForm(false)}>
                      {dict.common.cancel}
                    </button>
                  </div>
                </div>
              )}

              {activeRole.skills.length === 0 ? (
                <div class="sheet empty-state">
                  <p class="empty-desc">{dict.mastery.noSkillsYet}</p>
                  <button
                    type="button"
                    class="btn btn-primary btn-sm"
                    onClick={() => setShowSkillForm(true)}
                  >
                    <PlusIcon size={13} />
                    {dict.mastery.addSkillBtn}
                  </button>
                </div>
              ) : (
                <div class="role-grid">
                  <div class="role-skill-list">
                    {activeRole.skills.map((sk) => {
                      const isSel = activeSkill?.id === sk.id;
                      const wSum = Math.max(0.001, sk.weight_read + sk.weight_retain + sk.weight_prove);
                      const readPct = (sk.read_score / wSum) * 100;
                      const retainPct = (sk.retain_score / wSum) * 100;
                      const provePct = (sk.prove_score / wSum) * 100;
                      return (
                        <button
                          key={sk.id}
                          type="button"
                          class={`role-skill-btn ${isSel ? "active" : ""}`}
                          onClick={() => {
                            setSelectedSkillId(sk.id);
                            setShowProofForm(false);
                          }}
                        >
                          <div class="row-wrap" style={{ justifyContent: "space-between", width: "100%" }}>
                            <strong class="role-skill-name">{sk.name}</strong>
                            <span class="role-skill-lv tabular">
                              Lv.{sk.current_level.toFixed(1)}/{sk.target_level}
                            </span>
                          </div>
                          <div class="gate-meter" aria-hidden="true">
                            <span class="gate-seg gate-read" style={{ width: `${readPct}%` }} />
                            <span class="gate-seg gate-retain" style={{ width: `${retainPct}%` }} />
                            <span class="gate-seg gate-prove" style={{ width: `${provePct}%` }} />
                          </div>
                          <div class="row-wrap">
                            <span class={`badge ${stageBadgeClass(sk.stage)}`}>
                              {stageLabel(dict, sk.stage)}
                            </span>
                            {sk.is_rusty && (
                              <span class="badge badge-warn">{dict.mastery.rustyBadge}</span>
                            )}
                          </div>
                        </button>
                      );
                    })}
                  </div>

                  {activeSkill && (
                    <div class="sheet role-skill-detail stack-md">
                      <div class="row-wrap" style={{ justifyContent: "space-between", alignItems: "flex-start" }}>
                        <div class="stack-sm" style={{ flex: 1, minWidth: "200px" }}>
                          <div class="row-wrap">
                            <h3 class="empty-title">{activeSkill.name}</h3>
                            <span class={`badge ${stageBadgeClass(activeSkill.stage)}`}>
                              {stageLabel(dict, activeSkill.stage)}
                            </span>
                            {activeSkill.is_rusty && (
                              <span class="badge badge-warn">{dict.mastery.rustyBadge}</span>
                            )}
                          </div>
                          {activeSkill.description && (
                            <p class="empty-desc">{activeSkill.description}</p>
                          )}
                        </div>
                        <div class="row-wrap">
                          <span class="stat-value accent tabular" style={{ fontSize: "19px" }}>
                            Lv. {activeSkill.current_level.toFixed(1)} / {activeSkill.target_level}
                          </span>
                          {!activeRole.is_builtin && (
                            <button
                              type="button"
                              class="btn btn-sm btn-ghost"
                              onClick={() => void handleDeleteSkill(activeSkill.id)}
                            >
                              {dict.mastery.deleteSkillBtn}
                            </button>
                          )}
                        </div>
                      </div>

                      <div class="gate-breakdown">
                        <div class="gate-row">
                          <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                            <span class="gate-label">
                              <span class="gate-dot gate-read" />
                              {dict.mastery.gateRead}
                            </span>
                            <span class="tabular field-help">
                              <strong>{activeSkill.read_score.toFixed(1)}</strong> / {activeSkill.weight_read} ·{" "}
                              {activeSkill.assets_completed}/{activeSkill.read_target || activeSkill.assets_total}
                            </span>
                          </div>
                          <div class="meter-track">
                            <div
                              class="meter-fill gate-read"
                              style={{
                                width: `${activeSkill.weight_read > 0 ? Math.min(100, (activeSkill.read_score / activeSkill.weight_read) * 100) : 0}%`,
                              }}
                            />
                          </div>
                        </div>

                        <div class="gate-row">
                          <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                            <span class="gate-label">
                              <span class="gate-dot gate-retain" />
                              {dict.mastery.gateRetain} (FSRS-5)
                            </span>
                            <span class="tabular field-help">
                              <strong>{activeSkill.retain_score.toFixed(1)}</strong> / {activeSkill.weight_retain} ·{" "}
                              {formatCardsCount(lang, activeSkill.cards_total)} ·{" "}
                              {activeSkill.avg_stability_days.toFixed(1)}d
                            </span>
                          </div>
                          <div class="meter-track">
                            <div
                              class="meter-fill gate-retain"
                              style={{
                                width: `${activeSkill.weight_retain > 0 ? Math.min(100, (activeSkill.retain_score / activeSkill.weight_retain) * 100) : 0}%`,
                              }}
                            />
                          </div>
                        </div>

                        <div class="gate-row">
                          <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                            <span class="gate-label">
                              <span class="gate-dot gate-prove" />
                              {dict.mastery.gateProve}
                            </span>
                            <span class="tabular field-help">
                              <strong>{activeSkill.prove_score.toFixed(1)}</strong> / {activeSkill.weight_prove} ·{" "}
                              {activeSkill.proofs_completed}/{activeSkill.prove_target}
                            </span>
                          </div>
                          <div class="meter-track">
                            <div
                              class="meter-fill gate-prove"
                              style={{
                                width: `${activeSkill.weight_prove > 0 ? Math.min(100, (activeSkill.prove_score / activeSkill.weight_prove) * 100) : 0}%`,
                              }}
                            />
                          </div>
                        </div>
                      </div>

                      {activeSkill.coverage_status === "gap" && (
                        <div class="alert-box">
                          <span class="row-wrap" style={{ flex: 1, minWidth: "200px" }}>
                            <AlertIcon size={15} />
                            <span>{dict.mastery.gapNotice}</span>
                          </span>
                          <button type="button" class="btn btn-sm" onClick={onOpenCatalog}>
                            {dict.mastery.openCatalogBtn}
                          </button>
                        </div>
                      )}

                      {activeSkill.recommended_sources.length > 0 && (
                        <div class="skill-section">
                          <h4 class="section-label">{dict.mastery.recommendedHeading}</h4>
                          <div class="row-wrap">
                            {activeSkill.recommended_sources.map((rec, idx) =>
                              rec.kind === "catalog" ? (
                                <button
                                  key={idx}
                                  type="button"
                                  class="btn btn-sm"
                                  onClick={onOpenCatalog}
                                >
                                  <BookIcon size={13} />
                                  {rec.label}
                                </button>
                              ) : (
                                <a
                                  key={idx}
                                  class="btn btn-sm"
                                  href={rec.url ?? "#"}
                                  target="_blank"
                                  rel="noreferrer"
                                  style={{ textDecoration: "none" }}
                                >
                                  {rec.label}
                                  <ArrowUpRightIcon size={12} />
                                </a>
                              ),
                            )}
                          </div>
                        </div>
                      )}

                      <div class="skill-section">
                        <h4 class="section-label">{dict.mastery.modulesHeading}</h4>
                        {activeSkill.matched_assets.length === 0 ? (
                          <p class="field-help" style={{ margin: 0 }}>
                            {dict.mastery.noModulesYet}
                          </p>
                        ) : (
                          <div class="skill-list">
                            {activeSkill.matched_assets.slice(0, 12).map((a) => (
                              <div key={a.asset_id} class="skill-list-row">
                                <div class="stack-sm" style={{ gap: "2px", flex: 1, minWidth: "180px" }}>
                                  <span class="row-wrap" style={{ gap: "6px" }}>
                                    {a.completed && (
                                      <span class="badge badge-tier1">
                                        <CheckIcon size={11} />
                                      </span>
                                    )}
                                    <strong style={{ fontSize: "13.5px" }}>{a.title}</strong>
                                  </span>
                                  <span class="field-help">
                                    {a.collection_title} · {a.asset_type.toUpperCase()}
                                  </span>
                                </div>
                                <div class="row-wrap">
                                  <button
                                    type="button"
                                    class="btn btn-sm"
                                    onClick={() => onOpenAsset(a.asset_id)}
                                  >
                                    {dict.library.openReaderBtn}
                                  </button>
                                  {a.is_manual && (
                                    <button
                                      type="button"
                                      class="btn btn-sm btn-ghost"
                                      onClick={() => void handleUnlinkAsset(a.asset_id)}
                                    >
                                      {dict.mastery.unlinkBtn}
                                    </button>
                                  )}
                                </div>
                              </div>
                            ))}
                          </div>
                        )}
                        {allAssets.length > 0 && (
                          <div class="row-wrap" style={{ marginTop: "8px" }}>
                            <select
                              class="select"
                              style={{ flex: 1, minWidth: "180px" }}
                              value={assetToLink}
                              onChange={(e) =>
                                setAssetToLink((e.target as HTMLSelectElement).value)
                              }
                            >
                              <option value="">{dict.mastery.linkAssetLabel}...</option>
                              {allAssets.map((a) => (
                                <option key={a.id} value={a.id}>
                                  {a.collection_title} — {a.title}
                                </option>
                              ))}
                            </select>
                            <button
                              type="button"
                              class="btn btn-sm"
                              disabled={!assetToLink}
                              onClick={() => void handleLinkAsset()}
                            >
                              {dict.mastery.linkAssetBtn}
                            </button>
                          </div>
                        )}
                      </div>

                      <div class="skill-section">
                        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                          <h4 class="section-label" style={{ margin: 0 }}>
                            {dict.mastery.labsHeading}
                          </h4>
                          <button
                            type="button"
                            class="btn btn-primary btn-sm"
                            onClick={() => setShowProofForm((v) => !v)}
                          >
                            <PlusIcon size={13} />
                            {dict.mastery.logProofBtn}
                          </button>
                        </div>

                        {activeSkill.matched_coding.length === 0 ? (
                          <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                            <span class="field-help">{dict.mastery.noLabsYet}</span>
                            <button type="button" class="btn btn-sm" onClick={onGoCoding}>
                              <CodeIcon size={13} />
                              {dict.mastery.loadLabsHintBtn}
                            </button>
                          </div>
                        ) : (
                          <div class="skill-list">
                            {activeSkill.matched_coding.map((c) => (
                              <div key={c.task_id} class="skill-list-row">
                                <div class="stack-sm" style={{ gap: "2px", flex: 1, minWidth: "180px" }}>
                                  <span class="row-wrap" style={{ gap: "6px" }}>
                                    <span class={`badge ${c.passed ? "badge-tier1" : ""}`}>
                                      {c.passed ? dict.coding.passedBadge : c.language}
                                    </span>
                                    <strong style={{ fontSize: "13.5px" }}>{c.title}</strong>
                                  </span>
                                  <span class="field-help">
                                    {c.difficulty} · {c.attempts} attempts
                                  </span>
                                </div>
                                <div class="row-wrap">
                                  <button
                                    type="button"
                                    class="btn btn-sm"
                                    onClick={() => onOpenCodingTask(c.task_id)}
                                  >
                                    {dict.mastery.openLabBtn}
                                  </button>
                                  {c.is_manual && (
                                    <button
                                      type="button"
                                      class="btn btn-sm btn-ghost"
                                      onClick={() => void handleUnlinkLab(c.task_id)}
                                    >
                                      {dict.mastery.unlinkBtn}
                                    </button>
                                  )}
                                </div>
                              </div>
                            ))}
                          </div>
                        )}
                        {allCodingTasks.length > 0 && (
                          <div class="row-wrap" style={{ marginTop: "6px" }}>
                            <select
                              class="select"
                              style={{ flex: 1, minWidth: "180px" }}
                              value={labToLink}
                              onChange={(e) =>
                                setLabToLink((e.target as HTMLSelectElement).value)
                              }
                            >
                              <option value="">{dict.mastery.linkLabLabel}...</option>
                              {allCodingTasks.map((t) => (
                                <option key={t.id} value={t.id}>
                                  [{t.language}] {t.title}
                                </option>
                              ))}
                            </select>
                            <button
                              type="button"
                              class="btn btn-sm"
                              disabled={!labToLink}
                              onClick={() => void handleLinkLab()}
                            >
                              {dict.mastery.linkAssetBtn}
                            </button>
                          </div>
                        )}

                        {showProofForm && (
                          <div class="inline-add-box" style={{ padding: "14px" }}>
                            <div class="pill-group">
                              <button
                                type="button"
                                class={`pill ${proofType === "rubric_artifact" ? "active" : ""}`}
                                onClick={() => setProofType("rubric_artifact")}
                              >
                                {dict.mastery.proofTypeRubric}
                              </button>
                              <button
                                type="button"
                                class={`pill ${proofType === "external_proof" ? "active" : ""}`}
                                onClick={() => setProofType("external_proof")}
                              >
                                {dict.mastery.proofTypeExternal}
                              </button>
                            </div>
                            <div class="form-grid-2">
                              <div class="field">
                                <label class="field-label">{dict.mastery.proofTitleLabel}</label>
                                <input
                                  class="input"
                                  placeholder={dict.mastery.proofTitlePlaceholder}
                                  value={proofTitle}
                                  onInput={(e) => setProofTitle((e.target as HTMLInputElement).value)}
                                />
                              </div>
                              <div class="field">
                                <label class="field-label">{dict.mastery.proofRefLabel}</label>
                                <input
                                  class="input mono"
                                  placeholder={dict.mastery.proofRefPlaceholder}
                                  value={proofRef}
                                  onInput={(e) => setProofRef((e.target as HTMLInputElement).value)}
                                />
                              </div>
                            </div>
                            <div class="field">
                              <label class="field-label">{dict.mastery.proofNotesLabel}</label>
                              <textarea
                                class="textarea"
                                placeholder={dict.mastery.proofNotesPlaceholder}
                                value={proofNotes}
                                onInput={(e) => setProofNotes((e.target as HTMLTextAreaElement).value)}
                              />
                            </div>
                            {proofType === "rubric_artifact" && (
                              <div class="stack-sm">
                                <span class="field-label">{dict.mastery.proofRubricLabel}</span>
                                {rubric.map((r, idx) => (
                                  <div key={idx} class="row-wrap" style={{ gap: "8px" }}>
                                    <input
                                      type="checkbox"
                                      checked={r.met}
                                      onChange={(e) => {
                                        const checked = (e.target as HTMLInputElement).checked;
                                        setRubric((prev) =>
                                          prev.map((item, i) =>
                                            i === idx ? { ...item, met: checked } : item,
                                          ),
                                        );
                                      }}
                                    />
                                    <input
                                      class="input"
                                      style={{ flex: 1 }}
                                      value={r.label}
                                      onInput={(e) => {
                                        const val = (e.target as HTMLInputElement).value;
                                        setRubric((prev) =>
                                          prev.map((item, i) =>
                                            i === idx ? { ...item, label: val } : item,
                                          ),
                                        );
                                      }}
                                    />
                                  </div>
                                ))}
                              </div>
                            )}
                            <div class="row-wrap">
                              <button
                                type="button"
                                class="btn btn-primary btn-sm"
                                onClick={() => void handleSaveProof()}
                              >
                                {dict.common.save}
                              </button>
                              <button
                                type="button"
                                class="btn btn-sm"
                                onClick={() => setShowProofForm(false)}
                              >
                                {dict.common.cancel}
                              </button>
                            </div>
                          </div>
                        )}

                        {activeSkill.evidences.length > 0 && (
                          <div class="skill-list" style={{ marginTop: "6px" }}>
                            {activeSkill.evidences.map((ev) => (
                              <div key={ev.id} class="skill-list-row" style={{ alignItems: "flex-start" }}>
                                <div class="stack-sm" style={{ gap: "4px", flex: 1, minWidth: "200px" }}>
                                  <div class="row-wrap">
                                    <span
                                      class={`badge ${
                                        ev.passed ? "badge-tier1" : "badge-warn"
                                      }`}
                                    >
                                      {ev.evidence_type === "external_proof"
                                        ? dict.mastery.proofExternalBadge
                                        : ev.passed
                                          ? dict.mastery.proofRubricPassed
                                          : dict.mastery.proofRubricIncomplete}
                                    </span>
                                    <strong style={{ fontSize: "13.5px" }}>{ev.title}</strong>
                                  </div>
                                  <span class="field-help" style={{ overflowWrap: "anywhere" }}>
                                    {ev.notes}
                                  </span>
                                  {ev.artifact_ref && (
                                    <span class="field-help mono" style={{ overflowWrap: "anywhere" }}>
                                      {ev.artifact_ref}
                                    </span>
                                  )}
                                </div>
                                <button
                                  type="button"
                                  class="btn btn-sm btn-ghost"
                                  onClick={() => {
                                    void api
                                      .deleteSkillEvidence(ev.id)
                                      .then(() => {
                                        notify("success", dict.mastery.proofDeleted);
                                        return refreshAll(activeRole.id, activeSkill.id);
                                      })
                                      .catch((e) => notify("error", String(e)));
                                  }}
                                >
                                  {dict.items.deleteBtn}
                                </button>
                              </div>
                            ))}
                          </div>
                        )}
                      </div>
                    </div>
                  )}
                </div>
              )}
            </>
          )}
        </div>
      )}

      {tab === "stats" && (
        <div class="stack-md">
          <div class="stat-strip">
            <span class="stat-pair">
              <span class="stat-value accent">
                {report.overall_mastery_pct.toFixed(0)}%
              </span>
              <span>{dict.mastery.overallLabel}</span>
            </span>
            <span class="stat-pair">
              <span class="stat-value">
                {report.mastered_cards}/{report.total_verified_cards}
              </span>
              <span>{dict.mastery.masteredLabel}</span>
            </span>
            <span class="stat-pair">
              <span class="stat-value">
                {report.avg_stability_days.toFixed(1)}d
              </span>
              <span>{dict.mastery.avgStabilityLabel}</span>
            </span>
            <span class="stat-pair">
              <span class="stat-value">
                {report.coding_tasks_passed}/{report.coding_tasks_total}
              </span>
              <span>{dict.mastery.codingPassedLabel}</span>
            </span>
          </div>

          {isStatsEmpty ? (
            <div class="sheet">
              <div class="empty-state">
                <h2 class="empty-title">{dict.mastery.emptyTitle}</h2>
                <p class="empty-desc">{dict.mastery.emptyDesc}</p>
                <div class="row-wrap">
                  <button type="button" class="btn btn-primary" onClick={onGoReview}>
                    {dict.nav.today}
                  </button>
                  <button type="button" class="btn" onClick={onGoCoding}>
                    {dict.nav.coding}
                  </button>
                </div>
              </div>
            </div>
          ) : (
            <>
              <div class="sheet stack-md">
                <h2 class="empty-title">{dict.mastery.byDomainHeading}</h2>
                <div class="stack-md">
                  {report.domains.map((d) => {
                    const pct = Math.max(0, Math.min(100, d.mastery_pct));
                    return (
                      <div key={d.domain_tag} class="mastery-row">
                        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                          <div class="row-wrap">
                            <strong>{domainLabel(dict, d.domain_tag)}</strong>
                            <span class="badge tabular">
                              {d.mastered_cards}/{d.total_cards} {dict.mastery.masteredShort}
                            </span>
                            {d.coding_tasks_total > 0 && (
                              <span class="badge tabular">
                                {dict.mastery.labsShort}: {d.coding_tasks_passed}/
                                {d.coding_tasks_total}
                              </span>
                            )}
                            {d.leech_cards > 0 && (
                              <span class="badge badge-warn tabular">
                                {d.leech_cards} {dict.items.leechBadge}
                              </span>
                            )}
                          </div>
                          <span class="stat-value accent">{pct.toFixed(0)}%</span>
                        </div>
                        <div
                          class="meter-track"
                          role="progressbar"
                          aria-valuenow={Math.round(pct)}
                          aria-valuemin={0}
                          aria-valuemax={100}
                        >
                          <div class="meter-fill" style={{ width: `${pct}%` }} />
                        </div>
                        <div class="item-row-metrics">
                          <span>
                            {dict.mastery.avgStabilityLabel}:{" "}
                            <strong>{d.avg_stability_days.toFixed(1)}d</strong>
                          </span>
                          <span>
                            {dict.mastery.retrievabilityLabel}:{" "}
                            <strong>{d.avg_retrievability_pct.toFixed(0)}%</strong>
                          </span>
                          <span>
                            {dict.review.newStat}: <strong>{d.new_cards}</strong>
                          </span>
                          <span>
                            {dict.states[2]}: <strong>{d.reviewing_cards}</strong>
                          </span>
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>

              {report.sources.length > 0 && (
                <div class="sheet stack-md">
                  <h2 class="empty-title">{dict.mastery.bySourceHeading}</h2>
                  <div class="source-list">
                    {report.sources.map((s) => {
                      const pct = Math.max(0, Math.min(100, s.mastery_pct));
                      return (
                        <div
                          key={s.source_id}
                          class="source-row"
                          style={{ flexDirection: "column", alignItems: "stretch" }}
                        >
                          <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                            <div class="stack-sm" style={{ gap: "2px" }}>
                              <span class="source-name">{s.source_name}</span>
                              <span class="source-org">{s.verifier_org}</span>
                            </div>
                            <div class="row-wrap tabular">
                              <span class="badge">{formatCardsCount(lang, s.total_cards)}</span>
                              <span class="badge">{s.due_cards} {dict.review.dueStat}</span>
                              <span class="stat-value accent">{pct.toFixed(0)}%</span>
                            </div>
                          </div>
                          <div class="meter-track" style={{ marginTop: "8px" }}>
                            <div class="meter-fill" style={{ width: `${pct}%` }} />
                          </div>
                          <div class="provenance-row" style={{ marginTop: "6px" }}>
                            <span class="badge">{domainLabel(dict, s.domain_tag)}</span>
                            <span class="badge">{s.license}</span>
                            <span class="field-help tabular">
                              {dict.mastery.avgStabilityLabel}: {s.avg_stability_days.toFixed(1)}d
                            </span>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </div>
              )}
            </>
          )}
        </div>
      )}
    </div>
  );
}
