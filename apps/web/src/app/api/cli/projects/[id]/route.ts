import { NextRequest, NextResponse } from "next/server";
import { and, eq } from "drizzle-orm";

import { db } from "@/db";
import { projects } from "@/db/schema";
import { authenticateCliRequest } from "@/lib/auth";
import { isValidDiscordWebhookUrl } from "@/lib/discord";
import { isUuid } from "@/lib/validation";

export async function PATCH(
  req: NextRequest,
  context: { params: Promise<{ id: string }> },
) {
  const user = await authenticateCliRequest(req.headers.get("authorization"));
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const { id } = await context.params;
  if (!isUuid(id)) {
    return NextResponse.json({ error: "Project not found" }, { status: 404 });
  }

  const body = (await req.json().catch(() => null)) as {
    assetPattern?: string;
    defaultChangelog?: string | null;
    displayName?: string;
    discordWebhookUrl?: string | null;
  } | null;
  if (!body) {
    return NextResponse.json({ error: "Invalid JSON body" }, { status: 400 });
  }

  const updateFields: Record<string, unknown> = {
    updatedAt: new Date(),
  };

  if (body.discordWebhookUrl !== undefined) {
    const webhook = body.discordWebhookUrl?.trim() || null;
    if (webhook && !isValidDiscordWebhookUrl(webhook)) {
      return NextResponse.json(
        { error: "Enter a valid Discord webhook URL (https://discord.com/api/webhooks/...)" },
        { status: 400 },
      );
    }
    updateFields.discordWebhookUrl = webhook;
  }

  if (body.assetPattern !== undefined) {
    updateFields.assetPattern = body.assetPattern.trim() || "*.jar";
  }

  if (body.defaultChangelog !== undefined) {
    updateFields.defaultChangelog = body.defaultChangelog ?? null;
  }

  if (body.displayName !== undefined) {
    const trimmedDisplayName = body.displayName.trim();
    if (trimmedDisplayName) {
      updateFields.displayName = trimmedDisplayName;
    }
  }

  const [updated] = await db
    .update(projects)
    .set(updateFields)
    .where(and(eq(projects.id, id), eq(projects.userId, user.id)))
    .returning({
      id: projects.id,
      repoFullName: projects.repoFullName,
      displayName: projects.displayName,
      assetPattern: projects.assetPattern,
      defaultChangelog: projects.defaultChangelog,
      discordWebhookUrl: projects.discordWebhookUrl,
    });

  if (!updated) {
    return NextResponse.json({ error: "Project not found" }, { status: 404 });
  }

  return NextResponse.json({ project: updated });
}

export async function DELETE(
  req: NextRequest,
  context: { params: Promise<{ id: string }> },
) {
  const user = await authenticateCliRequest(req.headers.get("authorization"));
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const { id } = await context.params;
  if (!isUuid(id)) {
    return NextResponse.json({ error: "Project not found" }, { status: 404 });
  }

  const [deleted] = await db
    .delete(projects)
    .where(and(eq(projects.id, id), eq(projects.userId, user.id)))
    .returning({ id: projects.id });

  if (!deleted) {
    return NextResponse.json({ error: "Project not found" }, { status: 404 });
  }

  return NextResponse.json({ ok: true });
}
