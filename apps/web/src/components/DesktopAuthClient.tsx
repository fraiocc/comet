"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { useTranslations } from "next-intl";

import { Button } from "@/components/ui/Button";
import { CometLogo } from "@/components/ui/CometLogo";
import { FormAlert } from "@/components/ui/FieldError";
import { ArrowRightIcon } from "@/components/ui/Icons";

interface DesktopAuthClientProps {
  invalid: boolean;
  username: string;
  email: string | null;
  port: number;
  state: string;
}

export function DesktopAuthClient({
  invalid,
  username,
  email,
  port,
  state,
}: DesktopAuthClientProps) {
  const t = useTranslations("desktopAuth");
  const router = useRouter();
  const [authorizing, setAuthorizing] = useState(false);
  const [switching, setSwitching] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleOpenDesktop() {
    setError(null);
    setAuthorizing(true);
    try {
      const resp = await fetch("/api/cli/token", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ name: "Comet Desktop" }),
      });
      const data = (await resp.json().catch(() => ({}))) as { token?: string; error?: string };
      if (!resp.ok || !data.token) {
        setError(data.error ?? t("authorizeFailed"));
        setAuthorizing(false);
        return;
      }

      const callbackUrl = `http://127.0.0.1:${port}/callback?token=${encodeURIComponent(data.token)}&state=${encodeURIComponent(state)}`;
      window.location.href = callbackUrl;
    } catch {
      setError(t("authorizeFailed"));
      setAuthorizing(false);
    }
  }

  async function handleSwitchAccount() {
    setSwitching(true);
    try {
      await fetch("/api/auth/logout", { method: "POST" });
      const nextUrl = `/desktop-auth?port=${port}&state=${encodeURIComponent(state)}`;
      router.push(`/login?next=${encodeURIComponent(nextUrl)}`);
      router.refresh();
    } catch {
      setSwitching(false);
    }
  }

  return (
    <div className="flex min-h-screen items-center justify-center bg-[var(--bg)] px-5 py-12">
      <div className="w-full max-w-[440px] overflow-hidden rounded-[28px] bg-[#121116] p-8 ring-1 ring-inset ring-white/[0.08]">
        <div className="flex flex-col items-center text-center">
          <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-[#191822] ring-1 ring-inset ring-white/[0.08]">
            <CometLogo size={36} />
          </div>

          {invalid ? (
            <>
              <h1 className="mt-5 text-xl font-semibold tracking-tight text-white">
                {t("invalidTitle")}
              </h1>
              <p className="mt-2 text-sm leading-relaxed text-[var(--muted)]">
                {t("invalidDesc")}
              </p>
              <Link
                href="/dashboard"
                className="mt-6 inline-flex items-center gap-2 rounded-full bg-white/[0.06] px-5 py-2.5 text-sm font-medium text-white ring-1 ring-inset ring-white/[0.1] transition-colors hover:bg-white/[0.12]"
              >
                <span>{t("backToDashboard")}</span>
              </Link>
            </>
          ) : (
            <>
              <h1 className="mt-5 text-xl font-semibold tracking-tight text-white">
                {t("title")}
              </h1>
              <p className="mt-2 text-sm leading-relaxed text-[var(--muted)]">
                {t("subtitle")}
              </p>

              <div className="mt-6 flex w-full items-center gap-3.5 rounded-2xl bg-[var(--bg)]/85 px-4 py-3.5 text-left ring-1 ring-inset ring-white/[0.06]">
                <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-[#1a6dff]/15 text-sm font-semibold text-[#9cc4ff]">
                  {username.slice(0, 1).toUpperCase()}
                </div>
                <div className="min-w-0 flex-1">
                  <p className="truncate text-sm font-medium text-white">@{username}</p>
                  {email && (
                    <p className="truncate text-xs text-[var(--muted)]">{email}</p>
                  )}
                </div>
                <span className="rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
                  {t("signedInBadge")}
                </span>
              </div>

              <FormAlert message={error} className="mt-4 w-full text-left" />

              <Button
                type="button"
                variant="primary"
                size="lg"
                disabled={authorizing || switching}
                onClick={handleOpenDesktop}
                className="mt-6 w-full"
              >
                <span>{authorizing ? t("opening") : t("openInComet")}</span>
                {!authorizing && <ArrowRightIcon />}
              </Button>

              <button
                type="button"
                disabled={authorizing || switching}
                onClick={handleSwitchAccount}
                className="mt-4 cursor-pointer text-xs font-medium text-[var(--muted)] transition-colors hover:text-white disabled:opacity-50"
              >
                {switching ? t("switching") : t("switchAccount")}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
