import { NextRequest, NextResponse } from "next/server";
import { and, desc, eq } from "drizzle-orm";

import { db } from "@/db";
import { projects, publishHistory, type PublishResultItem } from "@/db/schema";
import { authenticateCliRequest, getSessionUser } from "@/lib/auth";
import { sendDiscordReleaseEmbed } from "@/lib/discord";
import { isUuid } from "@/lib/validation";

export async function GET(req: NextRequest) {
  const user =
    (await authenticateCliRequest(req.headers.get("authorization"))) ??
    (await getSessionUser());
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const rows = await db
    .select({
      id: publishHistory.id,
      projectId: publishHistory.projectId,
      repoFullName: projects.repoFullName,
      projectName: projects.displayName,
      releaseTag: publishHistory.releaseTag,
      assetName: publishHistory.assetName,
      source: publishHistory.source,
      results: publishHistory.results,
      createdAt: publishHistory.createdAt,
    })
    .from(publishHistory)
    .innerJoin(projects, eq(publishHistory.projectId, projects.id))
    .where(eq(projects.userId, user.id))
    .orderBy(desc(publishHistory.createdAt))
    .limit(50);

  return NextResponse.json({ history: rows });
}

export async function POST(req: NextRequest) {
  const user = await authenticateCliRequest(req.headers.get("authorization"));
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const body = (await req.json().catch(() => null)) as {
    projectId?: string;
    releaseTag?: string;
    assetName?: string;
    source?: string;
    results?: PublishResultItem[];
  } | null;

  if (!body || !body.projectId || !isUuid(body.projectId) || !body.releaseTag?.trim() || !body.assetName?.trim()) {
    return NextResponse.json(
      { error: "Valid projectId, releaseTag, and assetName are required" },
      { status: 400 },
    );
  }

  const [project] = await db
    .select()
    .from(projects)
    .where(and(eq(projects.id, body.projectId), eq(projects.userId, user.id)))
    .limit(1);

  if (!project) {
    return NextResponse.json({ error: "Project not found" }, { status: 404 });
  }

  const results = Array.isArray(body.results) ? body.results : [];
  const source = body.source === "ci" ? "ci" : "cli";

  const [entry] = await db
    .insert(publishHistory)
    .values({
      projectId: project.id,
      releaseTag: body.releaseTag.trim(),
      assetName: body.assetName.trim(),
      source,
      results,
    })
    .returning();

  let discordSent = false;
  if (project.discordWebhookUrl) {
    discordSent = await sendDiscordReleaseEmbed({
      webhookUrl: project.discordWebhookUrl,
      projectName: project.displayName,
      repoFullName: project.repoFullName,
      releaseTag: entry.releaseTag,
      assetName: entry.assetName,
      results,
    });
  }

  return NextResponse.json({ entry, discordSent }, { status: 201 });
}
