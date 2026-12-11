import { NextRequest, NextResponse } from "next/server";
import { and, eq } from "drizzle-orm";

import { db } from "@/db";
import { projects, targets, type LoaderAsset, type TargetDependency } from "@/db/schema";
import { authenticateCliRequest } from "@/lib/auth";
import { encryptSecret } from "@/lib/crypto";
import { isUuid } from "@/lib/validation";

export async function PATCH(
  req: NextRequest,
  context: { params: Promise<{ targetId: string }> },
) {
  const user = await authenticateCliRequest(req.headers.get("authorization"));
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const { targetId } = await context.params;
  if (!isUuid(targetId)) {
    return NextResponse.json({ error: "Target not found" }, { status: 404 });
  }

  const body = (await req.json().catch(() => null)) as {
    enabled?: boolean;
    externalProjectId?: string;
    token?: string;
    gameVersions?: string[];
    loaders?: string[];
    dependencies?: TargetDependency[];
    loaderAssets?: LoaderAsset[];
    platformVersions?: Record<string, string[]>;
    channel?: string | null;
    descriptionOverride?: string | null;
  } | null;

  if (!body) {
    return NextResponse.json({ error: "Invalid JSON body" }, { status: 400 });
  }

  const [record] = await db
    .select({ id: targets.id, kind: targets.kind })
    .from(targets)
    .innerJoin(projects, eq(targets.projectId, projects.id))
    .where(and(eq(targets.id, targetId), eq(projects.userId, user.id)))
    .limit(1);

  if (!record) {
    return NextResponse.json({ error: "Target not found" }, { status: 404 });
  }

  const updateFields: Record<string, unknown> = {
    updatedAt: new Date(),
  };

  if (typeof body.enabled === "boolean") updateFields.enabled = body.enabled;
  if (body.externalProjectId?.trim()) {
    const trimmedExternalId = body.externalProjectId.trim();
    if (record.kind === "curseforge" && !/^\d+$/.test(trimmedExternalId)) {
      return NextResponse.json(
        { error: "CurseForge project ID must be numeric (e.g. 238222)" },
        { status: 400 },
      );
    }
    updateFields.externalProjectId = trimmedExternalId;
  }
  if (body.token?.trim()) {
    updateFields.encryptedToken = encryptSecret(body.token.trim());
  }
  if (Array.isArray(body.gameVersions)) updateFields.gameVersions = body.gameVersions;
  if (Array.isArray(body.loaders)) updateFields.loaders = body.loaders;
  if (Array.isArray(body.dependencies)) updateFields.dependencies = body.dependencies;
  if (Array.isArray(body.loaderAssets)) updateFields.loaderAssets = body.loaderAssets;
  if (
    body.platformVersions &&
    typeof body.platformVersions === "object" &&
    !Array.isArray(body.platformVersions)
  ) {
    updateFields.platformVersions = body.platformVersions;
  }
  if (body.channel !== undefined) updateFields.channel = body.channel?.trim() || null;
  if (body.descriptionOverride !== undefined) {
    updateFields.descriptionOverride = body.descriptionOverride?.trim() || null;
  }

  if (Object.keys(updateFields).length === 1) {
    return NextResponse.json({ error: "No valid fields to update" }, { status: 400 });
  }

  const [updated] = await db
    .update(targets)
    .set(updateFields)
    .where(eq(targets.id, record.id))
    .returning({
      id: targets.id,
      kind: targets.kind,
      enabled: targets.enabled,
      externalProjectId: targets.externalProjectId,
      gameVersions: targets.gameVersions,
      loaders: targets.loaders,
      dependencies: targets.dependencies,
      loaderAssets: targets.loaderAssets,
      platformVersions: targets.platformVersions,
      channel: targets.channel,
      descriptionOverride: targets.descriptionOverride,
    });

  if (!updated) {
    return NextResponse.json({ error: "Target not found" }, { status: 404 });
  }

  return NextResponse.json({ ok: true, enabled: updated.enabled, target: updated });
}

export async function DELETE(
  req: NextRequest,
  context: { params: Promise<{ targetId: string }> },
) {
  const user = await authenticateCliRequest(req.headers.get("authorization"));
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const { targetId } = await context.params;
  if (!isUuid(targetId)) {
    return NextResponse.json({ error: "Target not found" }, { status: 404 });
  }

  const [record] = await db
    .select({ id: targets.id })
    .from(targets)
    .innerJoin(projects, eq(targets.projectId, projects.id))
    .where(and(eq(targets.id, targetId), eq(projects.userId, user.id)))
    .limit(1);

  if (!record) {
    return NextResponse.json({ error: "Target not found" }, { status: 404 });
  }

  await db.delete(targets).where(eq(targets.id, record.id));

  return NextResponse.json({ ok: true });
}
