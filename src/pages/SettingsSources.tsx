import { useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { domainLabel } from "../i18n";
import type {
  AppSettings,
  Language,
  SourceRecord,
  Theme,
  TrustTier,
} from "../types";
import { CheckIcon } from "../components/Icons";

interface SettingsSourcesProps {
  dict: TranslationDict;
  settings: AppSettings;
  sources: SourceRecord[];
  onSaveSettings: (next: AppSettings) => Promise<void>;
  onRefreshSources: () => Promise<void>;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

export function SettingsSources({
  dict,
  settings,
  sources,
  onSaveSettings,
  onRefreshSources,
  notify,
}: SettingsSourcesProps) {
  const [draft, setDraft] = useState<AppSettings>({ ...settings });
  const [showAddSource, setShowAddSource] = useState(false);

  const [slug, setSlug] = useState("");
  const [name, setName] = useState("");
  const [verifierOrg, setVerifierOrg] = useState("");
  const [trustTier, setTrustTier] = useState<TrustTier>("tier1");
  const [domainTag, setDomainTag] = useState("cybersecurity");
  const [license, setLicense] = useState("");
  const [originUrl, setOriginUrl] = useState("");
  const [adapterType, setAdapterType] = useState("local_pack");
  const [busy, setBusy] = useState(false);

  async function handleSave() {
    setBusy(true);
    try {
      await onSaveSettings(draft);
      notify("success", dict.settings.settingsSaved);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleCreateSource() {
    setBusy(true);
    try {
      await api.createSource({
        slug,
        name,
        verifier_org: verifierOrg,
        trust_tier: trustTier,
        license,
        origin_url: originUrl.trim() || null,
        adapter_type: adapterType,
        domain_tag: domainTag,
      });
      setSlug("");
      setName("");
      setVerifierOrg("");
      setLicense("");
      setOriginUrl("");
      setShowAddSource(false);
      notify("success", dict.settings.sourceCreated);
      await onRefreshSources();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div class="stack-md">
      <div class="page-title-block">
        <h1 class="page-title">{dict.settings.heading}</h1>
        <p class="page-subtitle">{dict.settings.subtitle}</p>
      </div>

      <div class="sheet stack-md">
        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
          <h2 class="empty-title">{dict.settings.registryHeading}</h2>
          <button
            type="button"
            class="btn btn-primary btn-sm"
            onClick={() => setShowAddSource((v) => !v)}
          >
            {dict.settings.addSourceBtn}
          </button>
        </div>

        {showAddSource && (
          <div class="inline-add-box stack-sm">
            <div class="form-grid-2">
              <div class="field">
                <label class="field-label">{dict.settings.sourceSlugLabel}</label>
                <input
                  class="input mono"
                  placeholder={dict.settings.sourceSlugPlaceholder}
                  value={slug}
                  onInput={(e) =>
                    setSlug((e.target as HTMLInputElement).value)
                  }
                />
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.sourceNameLabel}</label>
                <input
                  class="input"
                  placeholder={dict.settings.sourceNamePlaceholder}
                  value={name}
                  onInput={(e) =>
                    setName((e.target as HTMLInputElement).value)
                  }
                />
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.verifierLabel}</label>
                <input
                  class="input"
                  placeholder={dict.settings.verifierPlaceholder}
                  value={verifierOrg}
                  onInput={(e) =>
                    setVerifierOrg((e.target as HTMLInputElement).value)
                  }
                />
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.licenseLabel}</label>
                <input
                  class="input"
                  placeholder={dict.settings.licensePlaceholder}
                  value={license}
                  onInput={(e) =>
                    setLicense((e.target as HTMLInputElement).value)
                  }
                />
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.trustTierLabel}</label>
                <select
                  class="select"
                  value={trustTier}
                  onChange={(e) =>
                    setTrustTier(
                      (e.target as HTMLSelectElement).value as TrustTier,
                    )
                  }
                >
                  <option value="tier1">{dict.tiers.tier1}</option>
                  <option value="personal">{dict.tiers.personal}</option>
                </select>
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.domainLabel}</label>
                <input
                  class="input"
                  placeholder={dict.settings.domainPlaceholder}
                  value={domainTag}
                  onInput={(e) =>
                    setDomainTag((e.target as HTMLInputElement).value)
                  }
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
                      onClick={() => setDomainTag(opt.val)}
                    >
                      {opt.label}
                    </button>
                  ))}
                </div>
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.adapterLabel}</label>
                <select
                  class="select"
                  value={adapterType}
                  onChange={(e) =>
                    setAdapterType((e.target as HTMLSelectElement).value)
                  }
                >
                  <option value="local_pack">local_pack</option>
                  <option value="oer_git">oer_git</option>
                  <option value="kolibri">kolibri</option>
                  <option value="coding">coding</option>
                  <option value="imscc">imscc</option>
                </select>
              </div>
              <div class="field">
                <label class="field-label">{dict.settings.originUrlLabel}</label>
                <input
                  class="input"
                  placeholder="https://..."
                  value={originUrl}
                  onInput={(e) =>
                    setOriginUrl((e.target as HTMLInputElement).value)
                  }
                />
              </div>
            </div>
            <div class="row-wrap">
              <button
                type="button"
                class="btn btn-primary btn-sm"
                disabled={busy}
                onClick={() => void handleCreateSource()}
              >
                {dict.common.save}
              </button>
              <button
                type="button"
                class="btn btn-sm"
                onClick={() => setShowAddSource(false)}
              >
                {dict.common.cancel}
              </button>
            </div>
          </div>
        )}

        <div class="source-list">
          {sources.map((s) => (
            <div key={s.id} class="source-row">
              <div class="source-row-main">
                <span class="source-name">{s.name}</span>
                <span class="source-org">{s.verifier_org}</span>
                <div class="provenance-row">
                  <span
                    class={`badge ${s.trust_tier === "tier1" ? "badge-tier1" : ""}`}
                  >
                    <CheckIcon size={12} />
                    {s.trust_tier === "tier1"
                      ? dict.tiers.tier1
                      : dict.tiers.personal}
                  </span>
                  <span class="badge">{domainLabel(dict, s.domain_tag)}</span>
                  <span class="badge">{s.license}</span>
                  <span class="badge mono">{s.adapter_type}</span>
                </div>
              </div>
              <div class="row-wrap tabular" style={{ fontSize: "12.5px", color: "var(--text-secondary)" }}>
                <span>
                  {s.collection_count} {dict.settings.collectionsCount}
                </span>
                <span>·</span>
                <span>
                  {s.item_count} {dict.settings.itemsCount}
                </span>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div class="sheet stack-md">
        <h2 class="empty-title">{dict.settings.appSettingsHeading}</h2>

        <div class="field">
          <label class="field-label" for="set-dir">
            {dict.settings.libraryDirLabel}
          </label>
          <input
            id="set-dir"
            class="input mono"
            value={draft.library_dir}
            onInput={(e) =>
              setDraft({
                ...draft,
                library_dir: (e.target as HTMLInputElement).value,
              })
            }
          />
          <span class="field-help">{dict.settings.libraryDirHelp}</span>
        </div>

        <div class="form-grid-2">
          <div class="field">
            <label class="field-label" for="set-lang">
              {dict.settings.languageLabel}
            </label>
            <select
              id="set-lang"
              class="select"
              value={draft.language}
              onChange={(e) =>
                setDraft({
                  ...draft,
                  language: (e.target as HTMLSelectElement).value as Language,
                })
              }
            >
              <option value="en">English (Default)</option>
              <option value="id">Bahasa Indonesia</option>
            </select>
          </div>

          <div class="field">
            <label class="field-label" for="set-theme">
              {dict.settings.themeLabel}
            </label>
            <select
              id="set-theme"
              class="select"
              value={draft.theme}
              onChange={(e) =>
                setDraft({
                  ...draft,
                  theme: (e.target as HTMLSelectElement).value as Theme,
                })
              }
            >
              <option value="light">{dict.nav.switchThemeLight} (Warm Paper)</option>
              <option value="dark">{dict.nav.switchThemeDark} (Deep Slate)</option>
            </select>
          </div>
        </div>

        <div class="form-grid-2">
          <div class="field">
            <label class="field-label" for="set-new">
              {dict.settings.dailyNewLabel}
            </label>
            <input
              id="set-new"
              type="number"
              class="input tabular"
              value={draft.daily_new_limit}
              onInput={(e) =>
                setDraft({
                  ...draft,
                  daily_new_limit: Number(
                    (e.target as HTMLInputElement).value,
                  ),
                })
              }
            />
          </div>
          <div class="field">
            <label class="field-label" for="set-rev">
              {dict.settings.dailyReviewLabel}
            </label>
            <input
              id="set-rev"
              type="number"
              class="input tabular"
              value={draft.daily_review_limit}
              onInput={(e) =>
                setDraft({
                  ...draft,
                  daily_review_limit: Number(
                    (e.target as HTMLInputElement).value,
                  ),
                })
              }
            />
          </div>
          <div class="field">
            <label class="field-label" for="set-leech">
              {dict.settings.leechThresholdLabel}
            </label>
            <input
              id="set-leech"
              type="number"
              class="input tabular"
              value={draft.leech_threshold}
              onInput={(e) =>
                setDraft({
                  ...draft,
                  leech_threshold: Number(
                    (e.target as HTMLInputElement).value,
                  ),
                })
              }
            />
          </div>
          <div class="field">
            <label class="field-label" for="set-ret">
              {dict.settings.desiredRetentionLabel}
            </label>
            <input
              id="set-ret"
              type="number"
              step="0.01"
              min="0.75"
              max="0.98"
              class="input tabular"
              value={draft.desired_retention}
              onInput={(e) =>
                setDraft({
                  ...draft,
                  desired_retention: Number(
                    (e.target as HTMLInputElement).value,
                  ),
                })
              }
            />
          </div>
        </div>

        <div class="inline-add-box stack-sm">
          <strong>{dict.settings.aiHeading}</strong>
          <label class="row-wrap" style={{ fontSize: "13px" }}>
            <input
              type="checkbox"
              checked={draft.ai_enabled}
              onChange={(e) =>
                setDraft({
                  ...draft,
                  ai_enabled: (e.target as HTMLInputElement).checked,
                })
              }
            />
            {dict.settings.aiEnableLabel}
          </label>
          <div class="form-grid-2">
            <div class="field">
              <label class="field-label">{dict.settings.aiUrlLabel}</label>
              <input
                class="input mono"
                value={draft.ai_ollama_url}
                onInput={(e) =>
                  setDraft({
                    ...draft,
                    ai_ollama_url: (e.target as HTMLInputElement).value,
                  })
                }
              />
            </div>
            <div class="field">
              <label class="field-label">{dict.settings.aiModelLabel}</label>
              <input
                class="input mono"
                value={draft.ai_model}
                onInput={(e) =>
                  setDraft({
                    ...draft,
                    ai_model: (e.target as HTMLInputElement).value,
                  })
                }
              />
            </div>
          </div>
          <span class="field-help">{dict.settings.aiHelp}</span>
        </div>

        <div class="row-wrap">
          <button
            type="button"
            class="btn btn-primary"
            disabled={busy}
            onClick={() => void handleSave()}
          >
            {dict.settings.saveSettingsBtn}
          </button>
        </div>
      </div>
    </div>
  );
}
