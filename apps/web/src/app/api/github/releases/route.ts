import { NextRequest, NextResponse } from "next/server";

import { getSessionUser } from "@/lib/auth";
import { GitHubAuthError, fetchRepoReleases } from "@/lib/github";
import { withFreshGithubToken } from "@/lib/github-auth";

export async function GET(req: NextRequest) {
  const user = await getSessionUser();
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const repo = req.nextUrl.searchParams.get("repo")?.trim();
  if (!repo || !/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(repo)) {
    return NextResponse.json({ error: "Invalid repository format" }, { status: 400 });
  }

  try {
    const releases = user.encryptedGithubToken
      ? await withFreshGithubToken(user, (token) => fetchRepoReleases(repo, token))
      : await fetchRepoReleases(repo, null);
    return NextResponse.json({ releases });
  } catch (err) {
    if (err instanceof GitHubAuthError) {
      try {
        const publicReleases = await fetchRepoReleases(repo, null);
        return NextResponse.json({ releases: publicReleases });
      } catch {
        return NextResponse.json(
          { error: "GitHub token expired. Please reconnect GitHub.", code: "github_expired" },
          { status: 401 },
        );
      }
    }
    return NextResponse.json({ error: "Failed to load releases from GitHub" }, { status: 502 });
  }
}
