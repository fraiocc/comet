import { getTranslations } from "next-intl/server";

import { CometSkyShader } from "@/components/CometSkyShader";
import { CtaBanner } from "@/components/CtaBanner";
import { Footer } from "@/components/Footer";
import { Navbar } from "@/components/Navbar";
import { TerminalPreview } from "@/components/TerminalPreview";
import { LinkButton } from "@/components/ui/Button";
import { CometLogo } from "@/components/ui/CometLogo";
import { ArrowRightIcon } from "@/components/ui/Icons";
import { getSessionUser } from "@/lib/auth";
import { DESKTOP_VERSION } from "@/lib/version";

export default async function HomePage() {
  const t = await getTranslations("home");
  const user = await getSessionUser();

  return (
    <div className="min-h-screen overflow-x-clip">
      <Navbar username={user?.username} />

      <CometSkyShader className="-mt-20 min-h-[82vh] sm:min-h-[88vh]">
        <section className="mx-auto max-w-5xl px-5 pb-16 pt-32 sm:px-8 sm:pb-20 sm:pt-44">
          <div className="animate-fade-up mx-auto max-w-3xl text-center">
            <h1 className="text-[36px] font-semibold leading-[1.1] tracking-tight text-white sm:text-6xl lg:text-[68px]">
              {t("title")}
            </h1>

            <p className="mx-auto mt-5 max-w-xl text-base leading-relaxed text-[#c6c7dc] sm:mt-6 sm:text-xl">
              {t("subtitle")}
            </p>

            <div className="mt-8 flex flex-col items-stretch justify-center gap-3 sm:mt-9 sm:flex-row sm:items-center sm:gap-3.5">
              {user ? (
                <>
                  <LinkButton href="/dashboard" variant="primary" size="lg">
                    {t("ctaPrimary")}
                    <ArrowRightIcon />
                  </LinkButton>
                  <LinkButton
                    href="/download"
                    variant="secondary"
                    size="lg"
                    className="bg-[#12121d]/75 backdrop-blur-xl"
                  >
                    {t("ctaDownload")}
                  </LinkButton>
                </>
              ) : (
                <>
                  <LinkButton href="/register" variant="primary" size="lg">
                    {t("ctaRegister")}
                    <ArrowRightIcon />
                  </LinkButton>
                  <LinkButton
                    href="/download"
                    variant="secondary"
                    size="lg"
                    className="bg-[#12121d]/75 backdrop-blur-xl"
                  >
                    {t("ctaDownload")}
                  </LinkButton>
                </>
              )}
            </div>
          </div>

          <div className="animate-fade-up-delay-1 mt-16">
            <TerminalPreview
              command={t("cliSnippet")}
              line1={t("cliLine1")}
              line2={t("cliLine2")}
              line3={t("cliLine3")}
            />
          </div>
        </section>
      </CometSkyShader>

      <main className="mx-auto max-w-5xl px-5 sm:px-8">
        <section className="mt-14 border-y border-white/[0.06] py-10 sm:mt-20 sm:py-14">
          <div className="grid divide-y divide-white/[0.06] md:grid-cols-3 md:divide-x md:divide-y-0">
            <div className="pb-8 md:pb-0 md:pr-10">
              <h2 className="text-lg font-semibold tracking-tight text-white">
                {t("step1Title")}
              </h2>
              <p className="mt-2.5 text-sm leading-relaxed text-[var(--muted)]">
                {t("step1Desc")}
              </p>
            </div>

            <div className="py-8 md:px-10 md:py-0">
              <h2 className="text-lg font-semibold tracking-tight text-white">
                {t("step2Title")}
              </h2>
              <p className="mt-2.5 text-sm leading-relaxed text-[var(--muted)]">
                {t("step2Desc")}
              </p>
            </div>

            <div className="pt-8 md:pl-10 md:pt-0">
              <h2 className="text-lg font-semibold tracking-tight text-white">
                {t("step3Title")}
              </h2>
              <p className="mt-2.5 text-sm leading-relaxed text-[var(--muted)]">
                {t("step3Desc")}
              </p>
            </div>
          </div>
        </section>

        <section className="mt-16 grid items-center gap-10 sm:mt-24 lg:grid-cols-12 lg:gap-12">
          <div className="min-w-0 space-y-6 lg:col-span-5">
            <h2 className="text-2xl font-semibold tracking-tight text-white sm:text-4xl">
              {t("ciTitle")}
            </h2>
            <p className="text-sm leading-relaxed text-[var(--muted)] sm:text-base">
              {t("ciSubtitle")}
            </p>

            <div className="space-y-3 pt-2 text-sm text-[var(--muted)]">
              <div className="flex items-center justify-between border-b border-white/[0.05] pb-3">
                <span className="font-medium text-white">{t("platform1Title")}</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Public & Private</span>
              </div>
              <div className="flex items-center justify-between border-b border-white/[0.05] pb-3">
                <span className="font-medium text-white">{t("platform2Title")}</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Mods & Plugins</span>
              </div>
              <div className="flex items-center justify-between border-b border-white/[0.05] pb-3">
                <span className="font-medium text-white">{t("platform3Title")}</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Paper & Velocity</span>
              </div>
              <div className="flex items-center justify-between pb-1">
                <span className="font-medium text-white">{t("platform4Title")}</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Mods & Plugins</span>
              </div>
            </div>
          </div>

          <div className="min-w-0 lg:col-span-7">
            <div className="overflow-hidden rounded-2xl bg-[#0e0e14] ring-1 ring-inset ring-white/[0.06] sm:rounded-3xl">
              <div className="flex items-center justify-between gap-3 border-b border-white/[0.05] px-4 py-3 sm:px-6 sm:py-3.5">
                <span className="truncate font-mono text-xs text-[var(--muted)]">
                  .github/workflows/release.yml
                </span>
                <span className="shrink-0 font-mono text-[11px] text-[var(--subtle)]">
                  GitHub Actions
                </span>
              </div>
              <pre className="overflow-x-auto p-4 font-mono text-xs leading-6 sm:p-7 sm:text-[13px]">
                <code>
                  <span className="text-[#9cc4ff]">name</span>
                  <span className="text-[var(--subtle)]">:</span>{" "}
                  <span className="text-white">Publish Release</span>
                  {"\n"}
                  <span className="text-[#9cc4ff]">on</span>
                  <span className="text-[var(--subtle)]">:</span>
                  {"\n  "}
                  <span className="text-[#9cc4ff]">release</span>
                  <span className="text-[var(--subtle)]">:</span>
                  {"\n    "}
                  <span className="text-[#9cc4ff]">types</span>
                  <span className="text-[var(--subtle)]">:</span>{" "}
                  <span className="text-[#6ee7b7]">[published]</span>
                  {"\n\n"}
                  <span className="text-[#9cc4ff]">jobs</span>
                  <span className="text-[var(--subtle)]">:</span>
                  {"\n  "}
                  <span className="text-[#9cc4ff]">comet</span>
                  <span className="text-[var(--subtle)]">:</span>
                  {"\n    "}
                  <span className="text-[#9cc4ff]">runs-on</span>
                  <span className="text-[var(--subtle)]">:</span>{" "}
                  <span className="text-white">ubuntu-latest</span>
                  {"\n    "}
                  <span className="text-[#9cc4ff]">steps</span>
                  <span className="text-[var(--subtle)]">:</span>
                  {"\n      - "}
                  <span className="text-[#9cc4ff]">uses</span>
                  <span className="text-[var(--subtle)]">:</span>{" "}
                  <span className="text-[#cdeaff]">fraiocc/comet@v1</span>
                  {"\n        "}
                  <span className="text-[#9cc4ff]">with</span>
                  <span className="text-[var(--subtle)]">:</span>
                  {"\n          "}
                  <span className="text-[#9cc4ff]">comet-token</span>
                  <span className="text-[var(--subtle)]">:</span>{" "}
                  <span className="text-[#a070ff]">{"${{ secrets.COMET_TOKEN }}"}</span>
                </code>
              </pre>
            </div>
          </div>
        </section>

        <section className="mt-20 grid items-center gap-10 border-t border-white/[0.06] pt-16 sm:mt-28 sm:pt-20 lg:grid-cols-12 lg:gap-12">
          <div className="min-w-0 space-y-6 lg:col-span-5">
            <p className="font-mono text-xs uppercase tracking-[0.14em] text-[#9cc4ff]">
              {t("desktopPill", { version: DESKTOP_VERSION })}
            </p>
            <h2 className="text-2xl font-semibold tracking-tight text-white sm:text-4xl">
              {t("desktopTitle")}
            </h2>
            <p className="text-sm leading-relaxed text-[var(--muted)] sm:text-base">
              {t("desktopSubtitle")}
            </p>

            <div className="space-y-3 pt-1 text-sm text-[var(--muted)]">
              <div className="flex items-center justify-between border-b border-white/[0.05] pb-3">
                <span className="font-medium text-white">Runtime</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Rust &amp; GPUI</span>
              </div>
              <div className="flex items-center justify-between border-b border-white/[0.05] pb-3">
                <span className="font-medium text-white">Updates</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Built-in Auto-Updater</span>
              </div>
              <div className="flex items-center justify-between pb-1">
                <span className="font-medium text-white">Platforms</span>
                <span className="font-mono text-xs text-[var(--subtle)]">Windows · Linux · macOS</span>
              </div>
            </div>

            <div className="pt-2">
              <LinkButton href="/download" variant="primary" size="lg">
                {t("desktopCta")}
                <ArrowRightIcon />
              </LinkButton>
            </div>
          </div>

          <div className="min-w-0 lg:col-span-7">
            <div className="overflow-hidden rounded-2xl bg-[#0b0b10] shadow-[0_24px_72px_rgba(0,0,0,0.55)] ring-1 ring-inset ring-white/[0.07]">
              <div className="flex h-9 items-center justify-between border-b border-white/[0.06] bg-[#0e0d14] px-3.5">
                <div className="flex items-center gap-2">
                  <CometLogo size={15} />
                  <span className="text-xs font-semibold text-white">Comet</span>
                  <span className="text-[11px] text-[var(--subtle)]">/</span>
                  <span className="text-xs text-[var(--muted)]">Publish</span>
                </div>
                <div className="flex items-center gap-3">
                  <span className="rounded-full bg-white/[0.06] px-2 py-0.5 font-mono text-[10px] text-[var(--muted)]">
                    v{DESKTOP_VERSION}
                  </span>
                  <div className="flex items-center gap-2.5 text-[var(--subtle)]" aria-hidden="true">
                    <svg viewBox="0 0 16 16" fill="none" className="h-3 w-3">
                      <path d="M3 8H13" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
                    </svg>
                    <svg viewBox="0 0 16 16" fill="none" className="h-3 w-3">
                      <rect x="3" y="3" width="10" height="10" rx="2.2" stroke="currentColor" strokeWidth="1.5" />
                    </svg>
                    <svg viewBox="0 0 16 16" fill="none" className="h-3 w-3">
                      <path d="M3.5 3.5L12.5 12.5M12.5 3.5L3.5 12.5" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
                    </svg>
                  </div>
                </div>
              </div>

              <div className="grid sm:grid-cols-12">
                <div className="hidden border-r border-white/[0.05] bg-[#0c0b10] p-3 sm:col-span-4 sm:flex sm:flex-col sm:justify-between">
                  <div className="space-y-1">
                    <div className="rounded-lg px-2.5 py-1.5 text-xs text-[var(--muted)]">
                      Overview
                    </div>
                    <div className="rounded-lg bg-white/[0.08] px-2.5 py-1.5 text-xs font-medium text-white">
                      Publish
                    </div>
                    <div className="rounded-lg px-2.5 py-1.5 text-xs text-[var(--muted)]">
                      CLI Tools
                    </div>

                    <div className="pt-4">
                      <p className="px-2.5 text-[10px] font-semibold uppercase tracking-wider text-[var(--subtle)]">
                        Projects
                      </p>
                      <div className="mt-1.5 space-y-1">
                        <div className="flex items-center justify-between rounded-lg px-2.5 py-1.5 text-xs text-[#d6d7e6]">
                          <span className="flex items-center gap-2">
                            <span className="flex h-4 w-4 items-center justify-center rounded bg-[var(--accent-soft)] text-[9px] font-semibold text-[var(--accent)]">
                              P
                            </span>
                            placard
                          </span>
                          <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
                        </div>
                        <div className="flex items-center justify-between rounded-lg px-2.5 py-1.5 text-xs text-[var(--muted)]">
                          <span className="flex items-center gap-2">
                            <span className="flex h-4 w-4 items-center justify-center rounded bg-[var(--accent-soft)] text-[9px] font-semibold text-[var(--accent)]">
                              F
                            </span>
                            frpass
                          </span>
                          <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
                        </div>
                      </div>
                    </div>
                  </div>

                  <div className="mt-6 flex items-center gap-2 rounded-lg bg-[#121116] px-2.5 py-2 ring-1 ring-inset ring-white/[0.045]">
                    <span className="flex h-5 w-5 items-center justify-center rounded-full bg-[var(--accent-soft)] text-[10px] font-semibold text-[var(--accent)]">
                      R
                    </span>
                    <span className="truncate text-[11px] font-medium text-white">@ruewi</span>
                  </div>
                </div>

                <div className="space-y-4 p-4 sm:col-span-8 sm:p-5">
                  <div className="flex items-center justify-between gap-2">
                    <div>
                      <p className="text-sm font-semibold text-white">Release Published</p>
                      <p className="font-mono text-[11px] text-[var(--muted)]">
                        fraiocc/placard · v1.7.1
                      </p>
                    </div>
                    <span className="rounded-full bg-[var(--success-bg)] px-2.5 py-0.5 font-mono text-[11px] font-medium text-[var(--success)]">
                      100%
                    </span>
                  </div>

                  <div className="h-1.5 w-full overflow-hidden rounded-full bg-white/[0.06]">
                    <div className="h-full w-full rounded-full bg-[var(--success)]" />
                  </div>

                  <div className="grid grid-cols-2 gap-2.5">
                    <div className="rounded-xl bg-[#121116] p-3 ring-1 ring-inset ring-white/[0.05]">
                      <div className="flex items-center justify-between">
                        <span className="text-xs font-semibold text-white">Modrinth</span>
                        <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
                      </div>
                      <p className="mt-1 font-mono text-[11px] text-[var(--muted)]">u3xGW4Sy</p>
                      <p className="mt-2 font-mono text-[10px] text-[var(--success)]">Published</p>
                    </div>
                    <div className="rounded-xl bg-[#121116] p-3 ring-1 ring-inset ring-white/[0.05]">
                      <div className="flex items-center justify-between">
                        <span className="text-xs font-semibold text-white">Hangar</span>
                        <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
                      </div>
                      <p className="mt-1 font-mono text-[11px] text-[var(--muted)]">Fraio/Placard</p>
                      <p className="mt-2 font-mono text-[10px] text-[var(--success)]">Published</p>
                    </div>
                  </div>

                  <div className="space-y-1.5 rounded-xl bg-[#09090c]/85 p-3 font-mono text-[11px]">
                    <div className="flex items-center gap-2 text-[#d6d7e6]">
                      <span className="text-[var(--subtle)]">01</span>
                      <span className="h-1.5 w-1.5 rounded-full bg-[#9cc4ff]" />
                      <span className="truncate">Resolved v1.7.1 — placard-1.7.1.jar</span>
                    </div>
                    <div className="flex items-center gap-2 text-[#d6d7e6]">
                      <span className="text-[var(--subtle)]">02</span>
                      <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
                      <span className="truncate">Verified SHA-256 &amp; velocity split JAR</span>
                    </div>
                    <div className="flex items-center gap-2 text-[var(--success)]">
                      <span className="text-[var(--subtle)]">03</span>
                      <span className="h-1.5 w-1.5 rounded-full bg-[var(--success)]" />
                      <span className="truncate">Published to 2/2 targets in 1.4s</span>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </section>

        <CtaBanner
          isSignedIn={Boolean(user)}
          title={t("ctaBannerTitle")}
          subtitle={t("ctaBannerSubtitle")}
          primaryLabel={t("ctaPrimary")}
          registerLabel={t("ctaRegister")}
          signInLabel={t("ctaSignIn")}
        />
      </main>

      <Footer />
    </div>
  );
}
