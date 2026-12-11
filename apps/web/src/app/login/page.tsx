import { redirect } from "next/navigation";

import { AuthForm } from "@/components/AuthForm";
import { getSessionUser } from "@/lib/auth";

function safeNext(next?: string): string {
  if (next && next.startsWith("/") && !next.startsWith("//")) {
    return next;
  }
  return "/dashboard";
}

export default async function LoginPage({
  searchParams,
}: {
  searchParams: Promise<{ error?: string; next?: string }>;
}) {
  const { error, next } = await searchParams;
  const target = safeNext(next);

  const user = await getSessionUser();
  if (user) {
    redirect(target);
  }

  return <AuthForm mode="login" initialError={error ?? null} nextPath={target} />;
}
