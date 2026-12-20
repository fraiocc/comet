export type BadgeStyle = "card" | "strip" | "pill";

interface PlatformMeta {
  label: string;
  color: string;
  soft: string;
  text: string;
}

const PLATFORM_MAP: Record<string, PlatformMeta> = {
  modrinth: {
    label: "Modrinth",
    color: "#1bd96a",
    soft: "rgba(27,217,106,0.12)",
    text: "#6ee7b7",
  },
  hangar: {
    label: "Hangar",
    color: "#3b82f6",
    soft: "rgba(59,130,246,0.14)",
    text: "#9cc4ff",
  },
  curseforge: {
    label: "CurseForge",
    color: "#f16436",
    soft: "rgba(241,100,54,0.14)",
    text: "#fdba74",
  },
};

export interface BadgeInput {
  projectName: string;
  version: string | null;
  platforms: string[];
  style: BadgeStyle;
}

function escapeXml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

function resolvePlatforms(kinds: string[]): PlatformMeta[] {
  const seen = new Set<string>();
  const out: PlatformMeta[] = [];
  for (const kind of kinds) {
    const key = kind.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    const meta = PLATFORM_MAP[key];
    if (meta) {
      out.push(meta);
    } else if (key.trim()) {
      out.push({
        label: key.charAt(0).toUpperCase() + key.slice(1),
        color: "#9cc4ff",
        soft: "rgba(156,196,255,0.14)",
        text: "#cdeaff",
      });
    }
  }
  return out;
}

function cometLogoDefs(id: string): string {
  return `<linearGradient id="${id}" x1="0%" y1="100%" x2="100%" y2="0%">
    <stop offset="0%" stop-color="#f4fcff"/>
    <stop offset="35%" stop-color="#9cc4ff"/>
    <stop offset="75%" stop-color="#8296ff"/>
    <stop offset="100%" stop-color="#a070ff"/>
  </linearGradient>`;
}

function cometLogoSvg(x: number, y: number, size: number, gradId: string): string {
  const scale = size / 24;
  return `<g transform="translate(${x}, ${y}) scale(${scale.toFixed(4)})">
    <path d="M5.8 18.2c-1.8-1.8-1.8-4.7 0-6.5L15.4 3.4c.5-.4 1.1.2.7.7l-3.6 5.2 2.4-2.1c.4-.3.9.2.6.6l-3.8 5.2 4.9-3.9c.5-.4 1.1.2.7.7L12.3 18.2c-1.8 1.8-4.7 1.8-6.5 0Z" fill="url(#${gradId})"/>
    <path d="M5.6 5.2q.35 1.7 2.05 2.05-1.7.35-2.05 2.05-.35-1.7-2.05-2.05 1.7-.35 2.05-2.05Z" fill="url(#${gradId})"/>
    <path d="M18.6 16.2q.22 1.1 1.32 1.32-1.1.22-1.32 1.32-.22-1.1-1.32-1.32 1.1-.22 1.32-1.32Z" fill="url(#${gradId})"/>
  </g>`;
}

function cometBadgeBox(x: number, y: number, boxSize: number, gradId: string): string {
  const pad = boxSize * 0.14;
  const inner = boxSize - pad * 2;
  const rx = boxSize * 0.28;
  return `<g transform="translate(${x}, ${y})">
    <rect width="${boxSize}" height="${boxSize}" rx="${rx.toFixed(1)}" fill="#191826" stroke="rgba(156,196,255,0.24)" stroke-width="1"/>
    ${cometLogoSvg(pad, pad, inner, gradId)}
  </g>`;
}

export function parseBadgeStyle(raw: string | null): BadgeStyle {
  if (raw === "strip" || raw === "pill" || raw === "card") {
    return raw;
  }
  return "card";
}

export function renderBadgeSvg(input: BadgeInput): string {
  const name = input.projectName.trim() || "Comet";
  const plats = resolvePlatforms(input.platforms);
  const ver = input.version?.trim() || null;

  if (input.style === "pill") {
    return renderPillSvg(ver, plats);
  }
  if (input.style === "strip") {
    return renderStripSvg(name, ver, plats);
  }
  return renderCardSvg(name, ver, plats);
}

function renderCardSvg(name: string, ver: string | null, plats: PlatformMeta[]): string {
  const w = 396;
  const h = 92;
  const verText = ver ?? "unreleased";
  const verW = Math.max(54, verText.length * 7.4 + 18);

  let platItems = "";
  let px = 18;
  if (plats.length === 0) {
    platItems = `<text x="18" y="69" fill="#66657a" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="11.5">No releases published via Comet yet</text>`;
  } else {
    for (const p of plats) {
      const itemW = p.label.length * 6.9 + 20;
      platItems += `<g transform="translate(${px}, 56)"><circle cx="4" cy="9" r="3" fill="${p.color}"/><text x="12" y="13" fill="#d6d7e6" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="12" font-weight="500">${escapeXml(p.label)}</text></g>`;
      px += itemW + 8;
    }
  }

  const verFill = ver ? "rgba(26,109,255,0.2)" : "rgba(255,255,255,0.06)";
  const verStroke = ver ? "rgba(156,196,255,0.32)" : "rgba(255,255,255,0.1)";
  const verColor = ver ? "#cdeaff" : "#9897ad";

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-label="${escapeXml(name)} ${escapeXml(verText)} · Comet">
  <defs>${cometLogoDefs("cometCardGrad")}</defs>
  <rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="14" fill="#111016" stroke="rgba(255,255,255,0.09)" stroke-width="1"/>
  ${cometBadgeBox(18, 16, 24, "cometCardGrad")}
  <text x="51" y="33" fill="#ffffff" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="14.5" font-weight="700" letter-spacing="-0.015em">${escapeXml(name)}</text>
  <g transform="translate(${w - 18 - verW}, 16)">
    <rect width="${verW}" height="24" rx="12" fill="${verFill}" stroke="${verStroke}" stroke-width="1"/>
    <text x="${verW / 2}" y="15.5" text-anchor="middle" fill="${verColor}" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11.5" font-weight="600">${escapeXml(verText)}</text>
  </g>
  ${platItems}
  <g transform="translate(${w - 86}, 55)">
    <rect width="68" height="22" rx="11" fill="#181722" stroke="rgba(156,196,255,0.16)" stroke-width="1"/>
    ${cometLogoSvg(7, 4.5, 13, "cometCardGrad")}
    <text x="24" y="14.5" fill="#cdeaff" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="10.5" font-weight="600">Comet</text>
  </g>
</svg>`;
}

function renderStripSvg(name: string, ver: string | null, plats: PlatformMeta[]): string {
  const verText = ver ?? "unreleased";
  const verW = Math.max(48, verText.length * 7.2 + 16);
  const nameW = name.length * 7.8;
  const leftW = 36 + nameW + 10 + verW + 12;

  let items = "";
  let rx = leftW + 12;
  for (const p of plats) {
    const iw = p.label.length * 7 + 22;
    items += `<g transform="translate(${rx}, 8)"><rect width="${iw}" height="22" rx="7" fill="${p.soft}"/><circle cx="9" cy="11" r="2.8" fill="${p.color}"/><text x="16.5" y="14.5" fill="${p.text}" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="11" font-weight="600">${escapeXml(p.label)}</text></g>`;
    rx += iw + 6;
  }

  const w = Math.max(160, plats.length > 0 ? rx + 6 : leftW + 6);
  const stripH = 38;
  const tabW = 76;
  const tabH = 19;
  const tabX = Math.round((w - tabW) / 2);
  const h = stripH + tabH;
  const verFill = ver ? "rgba(26,109,255,0.22)" : "rgba(255,255,255,0.06)";
  const verStroke = ver ? "rgba(156,196,255,0.28)" : "rgba(255,255,255,0.1)";
  const verColor = ver ? "#cdeaff" : "#9897ad";

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-label="${escapeXml(name)} ${escapeXml(verText)} · Comet">
  <defs>
    ${cometLogoDefs("cometStripGrad")}
    <clipPath id="stripClip"><rect width="${w}" height="${stripH}" rx="11"/></clipPath>
  </defs>
  <g transform="translate(${tabX}, ${stripH - 1})">
    <path d="M 0 0 H ${tabW} V ${tabH - 8} Q ${tabW} ${tabH} ${tabW - 8} ${tabH} H 8 Q 0 ${tabH} 0 ${tabH - 8} Z" fill="#14131d" stroke="rgba(156,196,255,0.18)" stroke-width="1"/>
    ${cometLogoSvg(11, 3.2, 12.5, "cometStripGrad")}
    <text x="28" y="13" fill="#cdeaff" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="10.5" font-weight="600" letter-spacing="0.01em">Comet</text>
  </g>
  <g clip-path="url(#stripClip)">
    <rect width="${w}" height="${stripH}" fill="#100f15"/>
    <rect width="${leftW}" height="${stripH}" fill="#181722"/>
    <rect x="0.5" y="0.5" width="${w - 1}" height="${stripH - 1}" rx="10.5" fill="none" stroke="rgba(255,255,255,0.09)" stroke-width="1"/>
    ${plats.length > 0 ? `<line x1="${leftW}" y1="0" x2="${leftW}" y2="${stripH}" stroke="rgba(255,255,255,0.08)"/>` : ""}
    ${cometBadgeBox(9, 8, 22, "cometStripGrad")}
    <text x="39" y="23" fill="#ffffff" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="12.5" font-weight="700">${escapeXml(name)}</text>
    <g transform="translate(${39 + nameW + 8}, 8)">
      <rect width="${verW}" height="22" rx="7" fill="${verFill}" stroke="${verStroke}" stroke-width="1"/>
      <text x="${verW / 2}" y="14.5" text-anchor="middle" fill="${verColor}" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11" font-weight="600">${escapeXml(verText)}</text>
    </g>
    ${items}
  </g>
</svg>`;
}

function renderPillSvg(ver: string | null, plats: PlatformMeta[]): string {
  const rightText = ver
    ? ver + (plats.length > 0 ? ` · ${plats.map((p) => p.label).join(" + ")}` : "")
    : "unreleased";
  const lw = 82;
  const rw = Math.max(104, rightText.length * 6.9 + 24);
  const w = lw + rw;
  const h = 28;

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-label="Comet ${escapeXml(rightText)}">
  <defs>
    ${cometLogoDefs("cometPillGrad")}
    <clipPath id="pillClip"><rect width="${w}" height="${h}" rx="14"/></clipPath>
  </defs>
  <g clip-path="url(#pillClip)">
    <rect width="${w}" height="${h}" fill="#121116"/>
    <rect width="${lw}" height="${h}" fill="#191826"/>
    <line x1="${lw}" y1="0" x2="${lw}" y2="${h}" stroke="rgba(156,196,255,0.18)"/>
    ${cometLogoSvg(11, 7, 14, "cometPillGrad")}
    <text x="29" y="18" fill="#ffffff" font-family="ui-sans-serif, system-ui, -apple-system, sans-serif" font-size="11.5" font-weight="700">Comet</text>
    <text x="${lw + rw / 2}" y="18" text-anchor="middle" fill="#e4e4ef" font-family="ui-monospace, SFMono-Regular, Menlo, monospace" font-size="11.5" font-weight="600">${escapeXml(rightText)}</text>
  </g>
  <rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="13.5" fill="none" stroke="rgba(255,255,255,0.11)" stroke-width="1"/>
</svg>`;
}
