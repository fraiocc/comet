import Link from "next/link";
import { getTranslations } from "next-intl/server";

import { MobileNavMenu } from "@/components/MobileNavMenu";
import { NavLinks } from "@/components/NavLinks";
import { CometLogo } from "@/components/ui/CometLogo";
import { DownloadIcon, LogOutIcon } from "@/components/ui/Icons";

interface NavbarProps {
  username?: string | null;
}

export async function Navbar({ username }: NavbarProps) {
  const t = await getTranslations();

  const navItems = [
    { href: "/changelog", label: t("nav.changelog") },
    { href: "/pricing", label: t("nav.pricing") },
    ...(username ? [{ href: "/dashboard", label: t("nav.dashboard") }] : []),
  ];

  return (
    <header className="sticky top-0 z-40 border-b border-white/[0.06] bg-[#09090c]/80 backdrop-blur-md">
      <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-6 px-5 sm:px-8">
        <div className="flex items-center gap-7">
          <Link
            href="/"
            className="inline-flex shrink-0 items-center gap-2.5 text-[15px] font-semibold tracking-tight text-white transition-opacity hover:opacity-90"
          >
            <CometLogo size={24} />
            <span>{t("app.name")}</span>
          </Link>

          <span className="hidden h-4 w-px bg-white/[0.1] md:block" aria-hidden="true" />

          <nav aria-label="Primary">
            <NavLinks items={navItems} />
          </nav>
        </div>

        <div className="flex items-center gap-2 sm:gap-3">
          {username ? (
            <div className="group relative hidden md:block">
              <Link
                href="/dashboard"
                className="inline-flex h-9 items-center gap-2 rounded-full px-2.5 text-sm font-medium text-[#d4d5e6] transition-colors hover:bg-white/[0.06] hover:text-white"
              >
                <span className="flex h-6 w-6 items-center justify-center rounded-full bg-[var(--accent-soft)] text-[11px] font-semibold uppercase text-[var(--accent)]">
                  {username.slice(0, 1)}
                </span>
                <span>{username}</span>
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth={2}
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  className="h-3.5 w-3.5 text-[var(--subtle)] transition-transform duration-150 group-hover:rotate-180"
                  aria-hidden="true"
                >
                  <polyline points="6 9 12 15 18 9" />
                </svg>
              </Link>

              <div className="pointer-events-none invisible absolute right-0 top-full z-50 pt-2 opacity-0 transition-all duration-150 group-hover:pointer-events-auto group-hover:visible group-hover:opacity-100 group-focus-within:pointer-events-auto group-focus-within:visible group-focus-within:opacity-100">
                <div className="w-44 rounded-2xl bg-[#121116] p-1.5 shadow-[0_16px_48px_rgba(0,0,0,0.65)] ring-1 ring-inset ring-white/[0.08]">
                  <Link
                    href="/dashboard"
                    className="flex w-full items-center rounded-xl px-3 py-2 text-xs font-medium text-[var(--muted)] transition-colors hover:bg-white/[0.06] hover:text-white"
                  >
                    {t("nav.dashboard")}
                  </Link>
                  <form action="/api/auth/logout" method="post">
                    <button
                      type="submit"
                      className="flex w-full cursor-pointer items-center gap-2 rounded-xl px-3 py-2 text-xs font-medium text-[var(--muted)] transition-colors hover:bg-rose-500/15 hover:text-[#fda4af]"
                    >
                      <LogOutIcon className="h-3.5 w-3.5" />
                      <span>{t("nav.signOut")}</span>
                    </button>
                  </form>
                </div>
              </div>
            </div>
          ) : (
            <Link
              href="/login"
              className="hidden h-9 items-center rounded-full px-3.5 text-sm font-medium text-[var(--muted)] transition-colors hover:bg-white/[0.05] hover:text-white md:inline-flex"
            >
              {t("nav.signIn")}
            </Link>
          )}

          <Link
            href="/download"
            className="hidden h-9 items-center gap-1.5 rounded-full bg-[#1a6dff] px-4 text-sm font-semibold text-white transition-colors hover:bg-[#145ee6] md:inline-flex"
          >
            <DownloadIcon className="h-3.5 w-3.5" />
            <span>{t("nav.download")}</span>
          </Link>

          <MobileNavMenu
            appName={t("app.name")}
            items={navItems}
            username={username}
            downloadLabel={t("nav.download")}
            signInLabel={t("nav.signIn")}
            signOutLabel={t("nav.signOut")}
          />
        </div>
      </div>
    </header>
  );
}
