import { NextResponse } from "next/server";

import { getSessionUser } from "@/lib/auth";
import { GitHubAuthError, fetchUserRepos } from "@/lib/github";
import { withFreshGithubToken } from "@/lib/github-auth";

export async function GET() {
  const user = await getSessionUser();
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }
  if (!user.encryptedGithubToken) {
    return NextResponse.json(
      { error: "GitHub account not connected", code: "github_required" },
      { status: 400 },
    );
  }

  try {
    const repos = await withFreshGithubToken(user, (token) => fetchUserRepos(token));
    return NextResponse.json({ repos });
  } catch (err) {
    if (err instanceof GitHubAuthError) {
      return NextResponse.json(
        {
          error: "GitHub token expired or invalid. Please reconnect GitHub.",
          code: "github_expired",
        },
        { status: 401 },
      );
    }
    return NextResponse.json({ error: "Failed to load repositories from GitHub" }, { status: 502 });
  }
}
