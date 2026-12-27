import { NextRequest, NextResponse } from "next/server";
import { and, eq } from "drizzle-orm";

import { db } from "@/db";
import { cliTokens } from "@/db/schema";
import { authenticateCliRequest, getSessionUser } from "@/lib/auth";
import { isUuid } from "@/lib/validation";

export async function DELETE(
  req: NextRequest,
  context: { params: Promise<{ tokenId: string }> },
) {
  const user =
    (await authenticateCliRequest(req.headers.get("authorization"))) ??
    (await getSessionUser());
  if (!user) {
    return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
  }

  const { tokenId } = await context.params;
  if (!isUuid(tokenId)) {
    return NextResponse.json({ error: "Token not found" }, { status: 404 });
  }
  const [deleted] = await db
    .delete(cliTokens)
    .where(and(eq(cliTokens.id, tokenId), eq(cliTokens.userId, user.id)))
    .returning({ id: cliTokens.id });

  if (!deleted) {
    return NextResponse.json({ error: "Token not found" }, { status: 404 });
  }

  return NextResponse.json({ ok: true });
}
