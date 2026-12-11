import { eq } from "drizzle-orm";

import { db } from "@/db";
import { users } from "@/db/schema";
import { decryptSecret, encryptSecret } from "@/lib/crypto";
import { GitHubAuthError } from "@/lib/github";

interface StoredGithubToken {
  accessToken: string;
  refreshToken: string | null;
  expiresAt: number | null;
}

interface RefreshTokenResponse {
  access_token?: string;
  refresh_token?: string;
  expires_in?: number;
  error?: string;
}

const REFRESH_BUFFER_MS = 5 * 60 * 1000;

export function encodeGithubTokenPayload(params: {
  accessToken: string;
  refreshToken?: string | null;
  expiresIn?: number | null;
}): string {
  const payload: StoredGithubToken = {
    accessToken: params.accessToken,
    refreshToken: params.refreshToken ?? null,
    expiresAt:
      typeof params.expiresIn === "number" && params.expiresIn > 0
        ? Date.now() + params.expiresIn * 1000
        : null,
  };
  return encryptSecret(JSON.stringify(payload));
}

export function decodeGithubTokenPayload(encrypted: string): StoredGithubToken {
  const raw = decryptSecret(encrypted);
  if (raw.startsWith("{")) {
    try {
      const parsed = JSON.parse(raw) as Partial<StoredGithubToken>;
      if (typeof parsed.accessToken === "string" && parsed.accessToken.length > 0) {
        return {
          accessToken: parsed.accessToken,
          refreshToken: typeof parsed.refreshToken === "string" ? parsed.refreshToken : null,
          expiresAt: typeof parsed.expiresAt === "number" ? parsed.expiresAt : null,
        };
      }
    } catch {
      // Fall back to treating raw string as a legacy plain access token.
    }
  }
  return {
    accessToken: raw,
    refreshToken: null,
    expiresAt: null,
  };
}

async function exchangeRefreshToken(refreshToken: string): Promise<StoredGithubToken | null> {
  const clientId = process.env.GITHUB_CLIENT_ID;
  const clientSecret = process.env.GITHUB_CLIENT_SECRET;
  if (!clientId || !clientSecret) {
    return null;
  }

  const resp = await fetch("https://github.com/login/oauth/access_token", {
    method: "POST",
    headers: {
      Accept: "application/json",
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      client_id: clientId,
      client_secret: clientSecret,
      grant_type: "refresh_token",
      refresh_token: refreshToken,
    }),
    cache: "no-store",
  }).catch(() => null);

  if (!resp?.ok) {
    return null;
  }

  const data = (await resp.json().catch(() => null)) as RefreshTokenResponse | null;
  if (!data?.access_token) {
    return null;
  }

  return {
    accessToken: data.access_token,
    refreshToken: data.refresh_token ?? refreshToken,
    expiresAt:
      typeof data.expires_in === "number" && data.expires_in > 0
        ? Date.now() + data.expires_in * 1000
        : null,
  };
}

async function persistGithubToken(userId: string, payload: StoredGithubToken): Promise<void> {
  const encryptedGithubToken = encryptSecret(JSON.stringify(payload));
  await db
    .update(users)
    .set({ encryptedGithubToken })
    .where(eq(users.id, userId));
}

export async function getValidGithubToken(
  user: { id: string; encryptedGithubToken: string | null },
  options?: { forceRefresh?: boolean },
): Promise<string | null> {
  if (!user.encryptedGithubToken) {
    return null;
  }

  const stored = decodeGithubTokenPayload(user.encryptedGithubToken);
  const needsRefresh =
    Boolean(stored.refreshToken) &&
    (Boolean(options?.forceRefresh) ||
      (stored.expiresAt !== null && Date.now() >= stored.expiresAt - REFRESH_BUFFER_MS));

  if (needsRefresh && stored.refreshToken) {
    const refreshed = await exchangeRefreshToken(stored.refreshToken);
    if (refreshed) {
      await persistGithubToken(user.id, refreshed);
      return refreshed.accessToken;
    }
  }

  return stored.accessToken;
}

export async function withFreshGithubToken<T>(
  user: { id: string; encryptedGithubToken: string | null },
  fn: (token: string) => Promise<T>,
): Promise<T> {
  const token = await getValidGithubToken(user);
  if (!token) {
    throw new GitHubAuthError("GitHub account not connected");
  }

  try {
    return await fn(token);
  } catch (err) {
    if (err instanceof GitHubAuthError && user.encryptedGithubToken) {
      const stored = decodeGithubTokenPayload(user.encryptedGithubToken);
      if (stored.refreshToken) {
        const refreshed = await exchangeRefreshToken(stored.refreshToken);
        if (refreshed) {
          await persistGithubToken(user.id, refreshed);
          return await fn(refreshed.accessToken);
        }
      }
    }
    throw err;
  }
}
