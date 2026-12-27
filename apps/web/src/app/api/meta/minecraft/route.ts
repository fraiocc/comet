import { NextResponse } from "next/server";

import { APP_VERSION } from "@/lib/version";

const WEB_USER_AGENT = `comet-web/${APP_VERSION}`;
const META_CACHE_TTL_MS = 30 * 60 * 1000;
const META_CACHE_HEADERS = {
  "Cache-Control": "public, max-age=1800, s-maxage=3600, stale-while-revalidate=86400",
};

interface MinecraftMetaPayload {
  gameVersions: string[];
  velocityVersions: string[];
  waterfallVersions: string[];
  loaders: {
    plugins: string[];
    mods: string[];
  };
}

let cachedMeta: { data: MinecraftMetaPayload; expiresAt: number } | null = null;

interface ModrinthGameVersion {
  version: string;
  version_type: string;
  major: boolean;
}

interface ModrinthLoader {
  name: string;
  supported_project_types: string[];
}

const FALLBACK_VERSIONS = [
  "1.21.5",
  "1.21.4",
  "1.21.3",
  "1.21.2",
  "1.21.1",
  "1.21",
  "1.20.6",
  "1.20.5",
  "1.20.4",
  "1.20.3",
  "1.20.2",
  "1.20.1",
  "1.20",
];

const FALLBACK_PLUGIN_LOADERS = [
  "paper",
  "purpur",
  "spigot",
  "bukkit",
  "folia",
  "velocity",
  "waterfall",
  "bungeecord",
  "sponge",
];

const FALLBACK_MOD_LOADERS = [
  "fabric",
  "neoforge",
  "forge",
  "quilt",
  "liteloader",
  "rift",
];

const FALLBACK_VELOCITY_VERSIONS = [
  "4.3.1",
  "4.3.0",
  "4.2.1",
  "4.2.0",
  "4.1.1",
  "4.1.0",
  "4.0.0",
  "3.5",
  "3.4",
  "3.3",
  "3.2",
  "3.1",
  "3.0",
  "1.1",
  "1.0",
];

const FALLBACK_WATERFALL_VERSIONS = [
  "1.21",
  "1.20",
  "1.19",
  "1.18",
  "1.17",
  "1.16",
  "1.15",
  "1.14",
  "1.13",
  "1.12",
  "1.11",
];

interface PaperFillProject {
  versions?: Record<string, string[]>;
}

function normalizeProxyVersions(raw: PaperFillProject, fallback: string[]): string[] {
  const groups = Object.values(raw.versions ?? {});
  const flat = groups
    .flat()
    .map((v) => v.trim())
    .filter((v) => !/-SNAPSHOT$/i.test(v) && /^\d+\.\d+(\.\d+)?$/.test(v))
    .filter((v) => {
      const major = Number.parseInt(v.split(".")[0] ?? "0", 10);
      return major >= 3 || fallback.includes(v);
    });
  const merged = Array.from(new Set([...flat, ...fallback]));
  return merged.sort((a, b) => {
    const pa = a.split(".").map((n) => Number.parseInt(n, 10));
    const pb = b.split(".").map((n) => Number.parseInt(n, 10));
    for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
      const diff = (pb[i] ?? 0) - (pa[i] ?? 0);
      if (diff !== 0) return diff;
    }
    return 0;
  });
}

function isAtLeast120(version: string): boolean {
  const parts = version.split(".").map((n) => Number.parseInt(n, 10));
  if (parts.length < 2 || Number.isNaN(parts[0]) || Number.isNaN(parts[1])) {
    return false;
  }
  if (parts[0] >= 2) return true;
  return parts[0] === 1 && parts[1] >= 20;
}

export async function GET() {
  if (cachedMeta && Date.now() < cachedMeta.expiresAt) {
    return NextResponse.json(cachedMeta.data, { headers: META_CACHE_HEADERS });
  }

  try {
    const [versionsResp, loadersResp, velocityResp, waterfallResp] = await Promise.all([
      fetch("https://api.modrinth.com/v2/tag/game_version", {
        headers: { "User-Agent": WEB_USER_AGENT },
        signal: AbortSignal.timeout(4000),
        next: { revalidate: 3600 },
      }).catch(() => null),
      fetch("https://api.modrinth.com/v2/tag/loader", {
        headers: { "User-Agent": WEB_USER_AGENT },
        signal: AbortSignal.timeout(4000),
        next: { revalidate: 3600 },
      }).catch(() => null),
      fetch("https://fill.papermc.io/v3/projects/velocity", {
        headers: { "User-Agent": WEB_USER_AGENT },
        signal: AbortSignal.timeout(4000),
        next: { revalidate: 3600 },
      }).catch(() => null),
      fetch("https://fill.papermc.io/v3/projects/waterfall", {
        headers: { "User-Agent": WEB_USER_AGENT },
        signal: AbortSignal.timeout(4000),
        next: { revalidate: 3600 },
      }).catch(() => null),
    ]);

    let gameVersions = FALLBACK_VERSIONS;
    if (versionsResp?.ok) {
      const rawVersions = (await versionsResp.json()) as ModrinthGameVersion[];
      const releases = rawVersions
        .filter((v) => v.version_type === "release")
        .map((v) => v.version);

      const idx120 = releases.indexOf("1.20");
      if (idx120 >= 0) {
        gameVersions = releases.slice(0, idx120 + 1);
      } else {
        const filtered = releases.filter(isAtLeast120);
        if (filtered.length > 0) gameVersions = filtered;
      }
    }

    let pluginLoaders = FALLBACK_PLUGIN_LOADERS;
    let modLoaders = FALLBACK_MOD_LOADERS;
    if (loadersResp?.ok) {
      const rawLoaders = (await loadersResp.json()) as ModrinthLoader[];
      const plugins = rawLoaders
        .filter((l) => l.supported_project_types.includes("plugin"))
        .map((l) => l.name);
      const mods = rawLoaders
        .filter((l) => l.supported_project_types.includes("mod"))
        .map((l) => l.name);

      if (plugins.length > 0) pluginLoaders = plugins;
      if (mods.length > 0) modLoaders = mods;
    }

    let velocityVersions = FALLBACK_VELOCITY_VERSIONS;
    if (velocityResp?.ok) {
      const data = (await velocityResp.json().catch(() => null)) as PaperFillProject | null;
      if (data) {
        velocityVersions = normalizeProxyVersions(data, FALLBACK_VELOCITY_VERSIONS);
      }
    }

    let waterfallVersions = FALLBACK_WATERFALL_VERSIONS;
    if (waterfallResp?.ok) {
      const data = (await waterfallResp.json().catch(() => null)) as PaperFillProject | null;
      if (data) {
        waterfallVersions = normalizeProxyVersions(data, FALLBACK_WATERFALL_VERSIONS);
      }
    }

    const payload: MinecraftMetaPayload = {
      gameVersions,
      velocityVersions,
      waterfallVersions,
      loaders: {
        plugins: pluginLoaders,
        mods: modLoaders,
      },
    };
    cachedMeta = { data: payload, expiresAt: Date.now() + META_CACHE_TTL_MS };

    return NextResponse.json(payload, { headers: META_CACHE_HEADERS });
  } catch {
    return NextResponse.json(
      {
        gameVersions: FALLBACK_VERSIONS,
        velocityVersions: FALLBACK_VELOCITY_VERSIONS,
        waterfallVersions: FALLBACK_WATERFALL_VERSIONS,
        loaders: {
          plugins: FALLBACK_PLUGIN_LOADERS,
          mods: FALLBACK_MOD_LOADERS,
        },
      },
      { headers: { "Cache-Control": "public, max-age=120" } },
    );
  }
}
