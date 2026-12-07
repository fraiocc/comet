"use client";

import Image from "next/image";
import { useState } from "react";
import { useTranslations } from "next-intl";

import { Button } from "@/components/ui/Button";
import { DropdownSelect } from "@/components/ui/DropdownSelect";
import { FieldLabel, Input } from "@/components/ui/Field";
import { CheckIcon, PlusIcon } from "@/components/ui/Icons";
import { MultiSelectPicker } from "@/components/ui/MultiSelectPicker";
import type { ProviderProjectOption } from "@/app/api/providers/projects/route";
import type { LoaderAsset, TargetDependency } from "@/db/schema";

export type TargetKindOption = "modrinth" | "hangar" | "curseforge";

export interface MinecraftMeta {
  gameVersions: string[];
  velocityVersions?: string[];
  waterfallVersions?: string[];
  loaders: {
    plugins: string[];
    mods: string[];
  };
}

export const HANGAR_PLATFORMS = ["paper", "velocity", "waterfall"];
export const HANGAR_CHANNELS = ["Release", "Snapshot", "Alpha"];

const LOADER_LABELS: Record<string, string> = {
  neoforge: "NeoForge",
  bungeecord: "BungeeCord",
  liteloader: "LiteLoader",
  paper: "Paper",
  purpur: "Purpur",
  spigot: "Spigot",
  bukkit: "Bukkit",
  folia: "Folia",
  velocity: "Velocity",
  waterfall: "Waterfall",
  sponge: "Sponge",
  fabric: "Fabric",
  forge: "Forge",
  quilt: "Quilt",
  rift: "Rift",
};

export function formatLoaderName(value: string): string {
  return LOADER_LABELS[value.toLowerCase()] ?? value.charAt(0).toUpperCase() + value.slice(1);
}

interface StatusSwitchProps {
  enabled: boolean;
  onChange: (next: boolean) => void;
}

export function TargetStatusSwitch({ enabled, onChange }: StatusSwitchProps) {
  const t = useTranslations("project");
  return (
    <div>
      <FieldLabel>{t("targetStatus")}</FieldLabel>
      <div className="grid grid-cols-2 gap-1.5 rounded-xl bg-[var(--surface)] p-1">
        <button
          type="button"
          onClick={() => onChange(true)}
          className={`rounded-lg py-2 text-xs font-medium transition-colors cursor-pointer ${
            enabled
              ? "bg-[var(--success-bg)] text-[var(--success)]"
              : "text-[var(--muted)] hover:text-white"
          }`}
        >
          {t("enabled")}
        </button>
        <button
          type="button"
          onClick={() => onChange(false)}
          className={`rounded-lg py-2 text-xs font-medium transition-colors cursor-pointer ${
            !enabled
              ? "bg-[var(--surface-2)] text-white"
              : "text-[var(--muted)] hover:text-white"
          }`}
        >
          {t("disabled")}
        </button>
      </div>
    </div>
  );
}

interface ProviderProjectListProps {
  providerAccount: string | null;
  providerProjects: ProviderProjectOption[];
  projectSearch: string;
  onProjectSearchChange: (val: string) => void;
  loadingProvider: boolean;
  projectsLoaded: boolean;
  manualIdMode: boolean;
  onToggleManualMode: () => void;
  externalProjectId: string;
  onExternalProjectIdChange: (val: string) => void;
  onSelectProject: (proj: ProviderProjectOption) => void;
}

export function ProviderProjectList({
  providerAccount,
  providerProjects,
  projectSearch,
  onProjectSearchChange,
  loadingProvider,
  projectsLoaded,
  manualIdMode,
  onToggleManualMode,
  externalProjectId,
  onExternalProjectIdChange,
  onSelectProject,
}: ProviderProjectListProps) {
  const t = useTranslations("project");

  const normalizedSearch = projectSearch.trim().toLowerCase();
  const filtered = providerProjects.filter((p) => {
    if (!normalizedSearch) return true;
    return (
      p.title.toLowerCase().includes(normalizedSearch) ||
      p.slug.toLowerCase().includes(normalizedSearch) ||
      p.id.toLowerCase().includes(normalizedSearch) ||
      (p.owner?.toLowerCase().includes(normalizedSearch) ?? false)
    );
  });

  return (
    <div className="space-y-2.5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <span className="text-sm font-medium text-[var(--muted)]">{t("selectProject")}</span>
          {providerAccount && (
            <span className="inline-flex items-center gap-1.5 rounded-full bg-[var(--success-bg)] px-2.5 py-0.5 text-xs font-medium text-[var(--success)]">
              <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
              {providerAccount}
            </span>
          )}
        </div>
        <button
          type="button"
          onClick={onToggleManualMode}
          className="rounded-lg px-2 py-1 text-xs font-medium text-[var(--muted)] transition-colors hover:bg-[var(--surface)] hover:text-white cursor-pointer"
        >
          {t("manualIdToggle")}
        </button>
      </div>

      {manualIdMode ? (
        <Input
          id="externalProjectId"
          type="text"
          required
          placeholder={t("externalProjectIdPlaceholder")}
          value={externalProjectId}
          onChange={(e) => onExternalProjectIdChange(e.target.value)}
        />
      ) : loadingProvider ? (
        <div className="space-y-1.5">
          <div className="h-14 animate-pulse rounded-xl bg-[var(--surface)]" />
          <div className="h-14 animate-pulse rounded-xl bg-[var(--surface)]" />
          <div className="h-14 animate-pulse rounded-xl bg-[var(--surface)]" />
        </div>
      ) : !projectsLoaded ? (
        <div className="rounded-xl bg-[var(--surface)] px-4 py-8 text-center text-sm text-[var(--muted)]">
          {t("pasteTokenHint")}
        </div>
      ) : providerProjects.length === 0 ? (
        <div className="rounded-xl bg-[var(--surface)] px-4 py-8 text-center text-sm text-[var(--muted)]">
          {t("noProviderProjects")}
        </div>
      ) : (
        <div className="space-y-2">
          {providerProjects.length > 5 && (
            <Input
              type="text"
              value={projectSearch}
              onChange={(e) => onProjectSearchChange(e.target.value)}
              placeholder={t("searchProviderProjects")}
            />
          )}
          <div className="max-h-72 space-y-1.5 overflow-y-auto pr-1">
            {filtered.map((proj) => {
              const selected =
                externalProjectId === proj.id || externalProjectId === proj.slug;
              return (
                <button
                  key={proj.id}
                  type="button"
                  onClick={() => onSelectProject(proj)}
                  className={`group flex w-full items-center gap-3 rounded-xl px-3.5 py-3 text-left transition-colors duration-150 cursor-pointer ${
                    selected
                      ? "bg-[var(--surface-hover)] text-white"
                      : "bg-[var(--surface)] text-[var(--muted)] hover:bg-[var(--surface-2)] hover:text-white"
                  }`}
                >
                  {proj.iconUrl ? (
                    <Image
                      src={proj.iconUrl}
                      alt={proj.title}
                      width={34}
                      height={34}
                      unoptimized
                      className="h-8.5 w-8.5 shrink-0 rounded-lg bg-[var(--surface-2)] object-cover"
                    />
                  ) : (
                    <span className="flex h-8.5 w-8.5 shrink-0 items-center justify-center rounded-lg bg-[var(--surface-2)] text-xs font-semibold uppercase text-[var(--accent)]">
                      {proj.title.slice(0, 1)}
                    </span>
                  )}

                  <div className="min-w-0 flex-1">
                    <p className="truncate text-sm font-semibold text-white">{proj.title}</p>
                    <p className="mt-0.5 truncate font-mono text-[11px] text-[var(--subtle)]">
                      {proj.slug}
                    </p>
                  </div>

                  <div className="flex shrink-0 items-center gap-1.5">
                    {proj.owner && (
                      <span
                        className={`hidden rounded-md px-2 py-0.5 text-[11px] font-medium sm:inline-block ${
                          proj.isOrg
                            ? "bg-[var(--accent-soft)] text-[var(--accent)]"
                            : "bg-[var(--bg)]/70 text-[var(--muted)]"
                        }`}
                      >
                        {proj.owner}
                      </span>
                    )}
                    <span
                      className={`flex h-5 w-5 items-center justify-center rounded-full transition-colors ${
                        selected
                          ? "bg-[#1a6dff] text-white"
                          : "bg-[var(--surface-2)] text-transparent group-hover:bg-[var(--surface-hover)]"
                      }`}
                    >
                      <CheckIcon className="h-3 w-3" />
                    </span>
                  </div>
                </button>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
}

interface TargetConfigPanelProps {
  kind: TargetKindOption;
  meta: MinecraftMeta | null;
  loaderGroup: "plugins" | "mods";
  onLoaderGroupChange: (g: "plugins" | "mods") => void;
  selectedLoaders: string[];
  onLoadersChange: (next: string[]) => void;
  loaderAssets: LoaderAsset[];
  onLoaderAssetsChange: (next: LoaderAsset[]) => void;
  selectedVersions: string[];
  onVersionsChange: (next: string[]) => void;
  platformVersions: Record<string, string[]>;
  onPlatformVersionsChange: (next: Record<string, string[]>) => void;
  channel: string;
  onChannelChange: (c: string) => void;
  dependencies: TargetDependency[];
  newDepId: string;
  onNewDepIdChange: (v: string) => void;
  newDepUrl: string;
  onNewDepUrlChange: (v: string) => void;
  newDepType: TargetDependency["dependencyType"];
  onNewDepTypeChange: (v: TargetDependency["dependencyType"]) => void;
  onAddManualDep: () => void;
  onRemoveDep: (id: string) => void;
  onCopyFromLatest: () => void;
  copyingDeps: boolean;
  depsNotice: string | null;
  canCopyDeps: boolean;
  descriptionOverride: string;
  onDescriptionOverrideChange: (v: string) => void;
}

export function TargetConfigPanel({
  kind,
  meta,
  loaderGroup,
  onLoaderGroupChange,
  selectedLoaders,
  onLoadersChange,
  loaderAssets,
  onLoaderAssetsChange,
  selectedVersions,
  onVersionsChange,
  platformVersions,
  onPlatformVersionsChange,
  channel,
  onChannelChange,
  dependencies,
  newDepId,
  onNewDepIdChange,
  newDepUrl,
  onNewDepUrlChange,
  newDepType,
  onNewDepTypeChange,
  onAddManualDep,
  onRemoveDep,
  onCopyFromLatest,
  copyingDeps,
  depsNotice,
  canCopyDeps,
  descriptionOverride,
  onDescriptionOverrideChange,
}: TargetConfigPanelProps) {
  const t = useTranslations("project");
  const [newAssetPattern, setNewAssetPattern] = useState("");
  const [newAssetLoaders, setNewAssetLoaders] = useState<string[]>([]);

  function toggleNewAssetLoader(loader: string) {
    setNewAssetLoaders((prev) =>
      prev.includes(loader) ? prev.filter((item) => item !== loader) : [...prev, loader],
    );
  }

  function handleAddLoaderAsset() {
    const pattern = newAssetPattern.trim();
    const validLoaders = newAssetLoaders.filter((l) => selectedLoaders.includes(l));
    if (!pattern || validLoaders.length === 0) return;

    const cleaned = loaderAssets
      .map((entry) => ({
        ...entry,
        loaders: entry.loaders.filter((l) => !validLoaders.includes(l)),
      }))
      .filter((entry) => entry.loaders.length > 0);

    onLoaderAssetsChange([...cleaned, { pattern, loaders: validLoaders }]);
    setNewAssetPattern("");
    setNewAssetLoaders([]);
  }

  function handleRemoveLoaderAsset(index: number) {
    onLoaderAssetsChange(loaderAssets.filter((_, i) => i !== index));
  }

  const loaderOptions =
    kind === "hangar"
      ? HANGAR_PLATFORMS
      : loaderGroup === "plugins"
        ? (meta?.loaders.plugins ?? ["paper", "purpur", "spigot", "bukkit", "folia", "velocity"])
        : (meta?.loaders.mods ?? ["fabric", "neoforge", "forge", "quilt"]);

  return (
    <div className="space-y-5">
      <div className="space-y-4 rounded-2xl bg-[var(--bg)]/55 p-5">
        <div>
          <div className="mb-2.5 flex items-center justify-between gap-3">
            <span className="text-sm font-medium text-[var(--muted)]">{t("loaders")}</span>
            <div className="flex items-center gap-2.5">
              {kind !== "hangar" && (
                <div className="inline-flex rounded-lg bg-[var(--surface)] p-0.5">
                  <button
                    type="button"
                    onClick={() => onLoaderGroupChange("plugins")}
                    className={`rounded-md px-2.5 py-1 text-xs font-medium transition-colors cursor-pointer ${
                      loaderGroup === "plugins"
                        ? "bg-[#1a6dff] text-white"
                        : "text-[var(--muted)] hover:text-white"
                    }`}
                  >
                    {t("pluginsTab")}
                  </button>
                  <button
                    type="button"
                    onClick={() => onLoaderGroupChange("mods")}
                    className={`rounded-md px-2.5 py-1 text-xs font-medium transition-colors cursor-pointer ${
                      loaderGroup === "mods"
                        ? "bg-[#1a6dff] text-white"
                        : "text-[var(--muted)] hover:text-white"
                    }`}
                  >
                    {t("modsTab")}
                  </button>
                </div>
              )}
              {selectedLoaders.length > 0 && (
                <button
                  type="button"
                  onClick={() => onLoadersChange([])}
                  className="text-xs text-[var(--muted)] hover:text-white cursor-pointer"
                >
                  {t("clear")} ({selectedLoaders.length})
                </button>
              )}
            </div>
          </div>

          <MultiSelectPicker
            options={loaderOptions}
            selected={selectedLoaders}
            onChange={onLoadersChange}
            formatLabel={formatLoaderName}
            maxHeightClass="max-h-32"
          />

          {selectedLoaders.length > 0 && (
            <div className="mt-4 space-y-2.5 border-t border-white/[0.05] pt-3.5">
              <div>
                <span className="text-xs font-medium text-[var(--muted)]">
                  {t("loaderAssetsTitle")}
                </span>
                <p className="mt-0.5 text-[11px] leading-relaxed text-[var(--subtle)]">
                  {t("loaderAssetsHint")}
                </p>
              </div>

              {loaderAssets.length > 0 && (
                <div className="flex flex-wrap gap-2">
                  {loaderAssets.map((entry, idx) => (
                    <span
                      key={`${entry.pattern}-${idx}`}
                      className="inline-flex items-center gap-2 rounded-lg bg-[var(--surface)] px-2.5 py-1 text-xs font-medium text-white ring-1 ring-inset ring-white/[0.06]"
                    >
                      <span className="font-mono text-[#9cc4ff]">{entry.pattern}</span>
                      <span className="text-[11px] text-[var(--muted)]">
                        &rarr; {entry.loaders.map(formatLoaderName).join(", ")}
                      </span>
                      <button
                        type="button"
                        onClick={() => handleRemoveLoaderAsset(idx)}
                        className="ml-0.5 flex h-4 w-4 items-center justify-center rounded text-[var(--muted)] transition-colors hover:bg-rose-500/15 hover:text-[#fda4af] cursor-pointer"
                        aria-label="Remove split JAR rule"
                      >
                        &times;
                      </button>
                    </span>
                  ))}
                </div>
              )}

              <div className="space-y-2">
                <div className="flex flex-wrap gap-1.5">
                  {selectedLoaders.map((loader) => {
                    const active = newAssetLoaders.includes(loader);
                    return (
                      <button
                        key={loader}
                        type="button"
                        onClick={() => toggleNewAssetLoader(loader)}
                        className={`rounded-lg px-2.5 py-1 text-xs font-medium transition-colors cursor-pointer ${
                          active
                            ? "bg-[#1a6dff] text-white"
                            : "bg-[var(--surface)] text-[var(--muted)] ring-1 ring-inset ring-white/[0.06] hover:text-white"
                        }`}
                      >
                        {formatLoaderName(loader)}
                      </button>
                    );
                  })}
                </div>

                <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                  <input
                    type="text"
                    value={newAssetPattern}
                    onChange={(e) => setNewAssetPattern(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter") {
                        e.preventDefault();
                        handleAddLoaderAsset();
                      }
                    }}
                    placeholder={t("loaderAssetPatternPlaceholder")}
                    className="h-9 min-w-0 flex-1 rounded-xl bg-[var(--surface)] px-3 font-mono text-xs text-white placeholder:text-[var(--subtle)] ring-1 ring-inset ring-white/[0.06] outline-none transition-colors focus:bg-[var(--surface-2)] focus:ring-2 focus:ring-[#1a6dff]/40"
                  />
                  <button
                    type="button"
                    onClick={handleAddLoaderAsset}
                    disabled={
                      !newAssetPattern.trim() ||
                      !newAssetLoaders.some((l) => selectedLoaders.includes(l))
                    }
                    className="inline-flex h-9 shrink-0 items-center justify-center gap-1.5 rounded-xl bg-[var(--surface-2)] px-3.5 text-xs font-medium text-white ring-1 ring-inset ring-white/[0.06] transition-colors hover:bg-[var(--surface-hover)] disabled:opacity-40 cursor-pointer"
                  >
                    <PlusIcon className="h-3.5 w-3.5" />
                    {t("addLoaderAsset")}
                  </button>
                </div>
              </div>
            </div>
          )}
        </div>

        <div>
          <div className="mb-2.5 flex items-center justify-between gap-3">
            <span className="text-sm font-medium text-[var(--muted)]">{t("gameVersions")}</span>
            <div className="flex items-center gap-3 text-xs text-[var(--muted)]">
              <span>{t("selectedCount", { count: selectedVersions.length })}</span>
              {selectedVersions.length > 0 && (
                <button
                  type="button"
                  onClick={() => onVersionsChange([])}
                  className="hover:text-white cursor-pointer"
                >
                  {t("clear")}
                </button>
              )}
            </div>
          </div>

          <MultiSelectPicker
            options={meta?.gameVersions ?? []}
            selected={selectedVersions}
            onChange={onVersionsChange}
            searchable
            searchPlaceholder={t("searchVersions")}
            maxHeightClass="max-h-36"
          />
        </div>

        {selectedLoaders.some((l) => l.toLowerCase() === "velocity") && (
          <div>
            <div className="mb-2.5 flex items-center justify-between gap-3">
              <span className="text-sm font-medium text-[var(--muted)]">
                {t("velocityVersions")}
              </span>
              <div className="flex items-center gap-3 text-xs text-[var(--muted)]">
                <span>
                  {t("selectedCount", { count: (platformVersions.velocity ?? []).length })}
                </span>
                {(platformVersions.velocity ?? []).length > 0 && (
                  <button
                    type="button"
                    onClick={() =>
                      onPlatformVersionsChange({ ...platformVersions, velocity: [] })
                    }
                    className="hover:text-white cursor-pointer"
                  >
                    {t("clear")}
                  </button>
                )}
              </div>
            </div>

            <MultiSelectPicker
              options={meta?.velocityVersions ?? []}
              selected={platformVersions.velocity ?? []}
              onChange={(next) =>
                onPlatformVersionsChange({ ...platformVersions, velocity: next })
              }
              searchable
              searchPlaceholder={t("searchProxyVersions")}
              maxHeightClass="max-h-32"
            />
          </div>
        )}

        {selectedLoaders.some((l) => {
          const low = l.toLowerCase();
          return low === "waterfall" || low === "bungeecord";
        }) && (
          <div>
            <div className="mb-2.5 flex items-center justify-between gap-3">
              <span className="text-sm font-medium text-[var(--muted)]">
                {t("waterfallVersions")}
              </span>
              <div className="flex items-center gap-3 text-xs text-[var(--muted)]">
                <span>
                  {t("selectedCount", { count: (platformVersions.waterfall ?? []).length })}
                </span>
                {(platformVersions.waterfall ?? []).length > 0 && (
                  <button
                    type="button"
                    onClick={() =>
                      onPlatformVersionsChange({ ...platformVersions, waterfall: [] })
                    }
                    className="hover:text-white cursor-pointer"
                  >
                    {t("clear")}
                  </button>
                )}
              </div>
            </div>

            <MultiSelectPicker
              options={meta?.waterfallVersions ?? []}
              selected={platformVersions.waterfall ?? []}
              onChange={(next) =>
                onPlatformVersionsChange({ ...platformVersions, waterfall: next })
              }
              searchable
              searchPlaceholder={t("searchProxyVersions")}
              maxHeightClass="max-h-32"
            />
          </div>
        )}

        {kind === "hangar" && (
          <div>
            <FieldLabel>{t("channel")}</FieldLabel>
            <div className="grid grid-cols-3 gap-1.5 rounded-xl bg-[var(--surface)] p-1">
              {HANGAR_CHANNELS.map((c) => (
                <button
                  key={c}
                  type="button"
                  onClick={() => onChannelChange(c)}
                  className={`rounded-lg py-2 text-xs font-medium transition-colors cursor-pointer ${
                    channel === c
                      ? "bg-[#1a6dff] text-white"
                      : "text-[var(--muted)] hover:text-white"
                  }`}
                >
                  {c}
                </button>
              ))}
            </div>
          </div>
        )}
      </div>

      <div className="space-y-4 rounded-2xl bg-[var(--bg)]/55 p-5">
        <div className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-sm font-medium text-[var(--muted)]">{t("dependencies")}</span>
            {kind !== "curseforge" && (
              <Button
                type="button"
                variant="secondary"
                size="sm"
                disabled={copyingDeps || !canCopyDeps}
                onClick={onCopyFromLatest}
              >
                {copyingDeps ? t("copyingDeps") : t("copyFromLatest")}
              </Button>
            )}
          </div>

          {depsNotice && <p className="text-xs text-[var(--accent)]">{depsNotice}</p>}

          {dependencies.length > 0 && (
            <div className="flex flex-wrap gap-2">
              {dependencies.map((dep) => (
                <span
                  key={dep.projectId}
                  className="inline-flex items-center gap-2 rounded-lg bg-[var(--surface)] px-2.5 py-1 text-xs font-medium text-white ring-1 ring-inset ring-white/[0.06]"
                >
                  <span>{dep.name || dep.projectId}</span>
                  <span className="rounded bg-[var(--bg)]/80 px-1.5 py-0.5 text-[11px] text-[#9cc4ff]">
                    {dep.dependencyType}
                  </span>
                  {dep.externalUrl && (
                    <span
                      title={dep.externalUrl}
                      className="rounded bg-[var(--bg)]/80 px-1.5 py-0.5 text-[11px] text-[var(--muted)]"
                    >
                      {t("depExternalBadge")}
                    </span>
                  )}
                  <button
                    type="button"
                    onClick={() => onRemoveDep(dep.projectId)}
                    className="ml-0.5 flex h-4 w-4 items-center justify-center rounded text-[var(--muted)] transition-colors hover:bg-rose-500/15 hover:text-[#fda4af] cursor-pointer"
                    aria-label="Remove dependency"
                  >
                    &times;
                  </button>
                </span>
              ))}
            </div>
          )}

          <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
            <input
              type="text"
              value={newDepId}
              onChange={(e) => onNewDepIdChange(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  onAddManualDep();
                }
              }}
              placeholder={t("depIdPlaceholder")}
              className="h-10 min-w-0 flex-1 rounded-xl bg-[var(--surface)] px-3.5 text-sm text-white placeholder:text-[var(--subtle)] ring-1 ring-inset ring-white/[0.06] outline-none transition-colors focus:bg-[var(--surface-2)] focus:ring-2 focus:ring-[#1a6dff]/40"
            />
            <div className="w-full shrink-0 sm:w-36">
              <DropdownSelect
                size="sm"
                value={newDepType}
                onChange={onNewDepTypeChange}
                options={[
                  { value: "required", label: t("depRequired") },
                  { value: "optional", label: t("depOptional") },
                  ...(kind !== "hangar"
                    ? [
                        { value: "incompatible" as const, label: t("depIncompatible") },
                        { value: "embedded" as const, label: t("depEmbedded") },
                      ]
                    : []),
                ]}
              />
            </div>
            <button
              type="button"
              onClick={onAddManualDep}
              disabled={!newDepId.trim()}
              className="inline-flex h-10 shrink-0 items-center justify-center gap-1.5 rounded-xl bg-[var(--surface-2)] px-4 text-xs font-medium text-white ring-1 ring-inset ring-white/[0.06] transition-colors hover:bg-[var(--surface-hover)] disabled:opacity-40 cursor-pointer"
            >
              <PlusIcon className="h-3.5 w-3.5" />
              {t("addDep")}
            </button>
          </div>

          {kind === "hangar" && (
            <input
              type="url"
              value={newDepUrl}
              onChange={(e) => onNewDepUrlChange(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  onAddManualDep();
                }
              }}
              placeholder={t("depUrlPlaceholder")}
              className="h-10 w-full rounded-xl bg-[var(--surface)] px-3.5 text-sm text-white placeholder:text-[var(--subtle)] ring-1 ring-inset ring-white/[0.06] outline-none transition-colors focus:bg-[var(--surface-2)] focus:ring-2 focus:ring-[#1a6dff]/40"
            />
          )}
        </div>

        <div className="border-t border-white/[0.05] pt-4">
          <FieldLabel htmlFor="descriptionOverride">{t("descriptionOverride")}</FieldLabel>
          <textarea
            id="descriptionOverride"
            rows={2}
            placeholder={t("descriptionOverridePlaceholder")}
            value={descriptionOverride}
            onChange={(e) => onDescriptionOverrideChange(e.target.value)}
            className="w-full resize-none rounded-xl bg-[var(--surface)] px-3.5 py-2.5 text-sm text-white placeholder:text-[var(--subtle)] ring-1 ring-inset ring-white/[0.06] outline-none transition-colors focus:bg-[var(--surface-2)] focus:ring-2 focus:ring-[#1a6dff]/40"
          />
        </div>
      </div>
    </div>
  );
}
