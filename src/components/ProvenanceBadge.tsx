import type { TranslationDict } from "../i18n/en";
import { domainLabel, formatLocator } from "../i18n";
import { CheckIcon } from "./Icons";

interface ProvenanceBadgeProps {
  dict: TranslationDict;
  verifierOrg: string;
  trustTier: "tier1" | "personal";
  license: string;
  domainTag: string;
  locatorJson?: string;
}

export function ProvenanceBadge({
  dict,
  verifierOrg,
  trustTier,
  license,
  domainTag,
  locatorJson,
}: ProvenanceBadgeProps) {
  const locLabel = locatorJson ? formatLocator(locatorJson) : "";
  return (
    <div class="provenance-row">
      <span class={`badge ${trustTier === "tier1" ? "badge-tier1" : ""}`}>
        <CheckIcon size={12} />
        {trustTier === "tier1" ? dict.tiers.tier1 : dict.tiers.personal}
      </span>
      <span class="badge">{verifierOrg}</span>
      <span class="badge">{domainLabel(dict, domainTag)}</span>
      <span class="badge">{license}</span>
      {locLabel && locLabel !== "—" && (
        <span class="badge mono">{locLabel}</span>
      )}
    </div>
  );
}
