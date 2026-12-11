"use client";

import { useState, useSyncExternalStore } from "react";
import { useTranslations } from "next-intl";

import { CometLogo } from "@/components/ui/CometLogo";
import { ArrowRightIcon, ExternalLinkIcon } from "@/components/ui/Icons";
import { DESKTOP_VERSION } from "@/lib/version";

type DesktopPlatform = "windows" | "macos" | "linux";

interface DesktopDownloadCardProps {
  repoUrl: string;
}

interface PlatformOption {
  id: DesktopPlatform;
  label: string;
  arch: string;
  file: string;
}

const PLATFORMS: PlatformOption[] = [
  {
    id: "windows",
    label: "Windows",
    arch: "x86_64 · .exe",
    file: "comet-desktop-windows-x86_64.exe",
  },
  {
    id: "linux",
    label: "Linux",
    arch: "x86_64 · .tar.gz",
    file: "comet-desktop-linux-x86_64.tar.gz",
  },
  {
    id: "macos",
    label: "macOS",
    arch: "Apple Silicon · .tar.gz",
    file: "comet-desktop-macos-aarch64.tar.gz",
  },
];

function detectPlatform(): DesktopPlatform {
  if (typeof navigator === "undefined") return "windows";
  const ua = navigator.userAgent.toLowerCase();
  if (ua.includes("mac")) return "macos";
  if (ua.includes("linux")) return "linux";
  return "windows";
}

function subscribeNoop() {
  return () => {};
}

function getServerPlatform(): DesktopPlatform {
  return "windows";
}

export function DesktopDownloadCard({ repoUrl }: DesktopDownloadCardProps) {
  const t = useTranslations("download");
  const detected = useSyncExternalStore(subscribeNoop, detectPlatform, getServerPlatform);
  const [manualSelection, setManualSelection] = useState<DesktopPlatform | null>(null);
  const selected = manualSelection ?? detected;

  const tag = `desktop-v${DESKTOP_VERSION}`;
  const cleanRepo = repoUrl.replace(/\/+$/, "");
  const active = PLATFORMS.find((p) => p.id === selected) ?? PLATFORMS[0];
  const downloadUrl = `${cleanRepo}/releases/download/${tag}/${active.file}`;
  const releasePageUrl = `${cleanRepo}/releases/tag/${tag}`;

  return (
    <div className="overflow-hidden rounded-[28px] bg-[#121116] ring-1 ring-inset ring-white/[0.08]">
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-white/[0.06] px-6 py-5 sm:px-8">
        <div className="flex items-center gap-3.5">
          <div className="flex h-11 w-11 items-center justify-center rounded-2xl bg-[#191822] ring-1 ring-inset ring-white/[0.08]">
            <CometLogo size={28} />
          </div>
          <div>
            <div className="flex items-center gap-2.5">
              <h2 className="text-lg font-semibold tracking-tight text-white">
                {t("desktopTitle")}
              </h2>
              <span className="rounded-full bg-[#1a6dff]/15 px-2.5 py-0.5 font-mono text-[11px] font-medium text-[#9cc4ff] ring-1 ring-inset ring-[#1a6dff]/30">
                v{DESKTOP_VERSION}
              </span>
            </div>
            <p className="mt-0.5 text-xs text-[var(--muted)]">{t("desktopBadge")}</p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          {PLATFORMS.map((platform) => {
            const isActive = platform.id === selected;
            return (
              <button
                key={platform.id}
                type="button"
                onClick={() => setManualSelection(platform.id)}
                className={`cursor-pointer rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors ${
                  isActive
                    ? "bg-[#1a6dff] text-white"
                    : "text-[var(--muted)] hover:bg-white/[0.06] hover:text-white"
                }`}
              >
                {platform.label}
              </button>
            );
          })}
        </div>
      </div>

      <div className="p-6 sm:p-8">
        <p className="max-w-2xl text-sm leading-relaxed text-[var(--muted)]">
          {t("desktopSubtitle")}
        </p>

        <div className="mt-6 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div className="flex flex-wrap items-center gap-3">
            <a
              href={downloadUrl}
              className="inline-flex items-center justify-center gap-2 rounded-full bg-[#1a6dff] px-6 py-3 text-sm font-medium text-white transition-colors hover:bg-[#145ee6]"
            >
              <span>{t("desktopDownloadCta", { platform: active.label })}</span>
              <ArrowRightIcon />
            </a>
            <a
              href={releasePageUrl}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1.5 rounded-full bg-white/[0.05] px-4 py-3 text-xs font-medium text-[#c6c7dc] ring-1 ring-inset ring-white/[0.08] transition-colors hover:bg-white/[0.1] hover:text-white"
            >
              <span>{t("desktopAllReleases")}</span>
              <ExternalLinkIcon className="h-3.5 w-3.5" />
            </a>
          </div>

          <span className="font-mono text-xs text-[var(--subtle)]">{active.arch}</span>
        </div>

        <div className="mt-6 grid gap-3 border-t border-white/[0.06] pt-5 sm:grid-cols-3">
          <div className="rounded-2xl bg-[var(--bg)]/70 px-4 py-3 ring-1 ring-inset ring-white/[0.05]">
            <p className="text-xs font-medium text-white">{t("desktopFeat1Title")}</p>
            <p className="mt-1 text-xs leading-relaxed text-[var(--muted)]">
              {t("desktopFeat1Desc")}
            </p>
          </div>
          <div className="rounded-2xl bg-[var(--bg)]/70 px-4 py-3 ring-1 ring-inset ring-white/[0.05]">
            <p className="text-xs font-medium text-white">{t("desktopFeat2Title")}</p>
            <p className="mt-1 text-xs leading-relaxed text-[var(--muted)]">
              {t("desktopFeat2Desc")}
            </p>
          </div>
          <div className="rounded-2xl bg-[var(--bg)]/70 px-4 py-3 ring-1 ring-inset ring-white/[0.05]">
            <p className="text-xs font-medium text-white">{t("desktopFeat3Title")}</p>
            <p className="mt-1 text-xs leading-relaxed text-[var(--muted)]">
              {t("desktopFeat3Desc")}
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
