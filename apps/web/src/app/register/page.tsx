import { redirect } from "next/navigation";

import { AuthForm } from "@/components/AuthForm";
import { getSessionUser } from "@/lib/auth";

function safeNext(next?: string): string {
  if (next && next.startsWith("/") && !next.startsWith("//")) {
    return next;
  }
  return "/dashboard";
}

export default async function RegisterPage({
  searchParams,
}: {
  searchParams: Promise<{ next?: string }>;
}) {
  const { next } = await searchParams;
  const target = safeNext(next);

  const user = await getSessionUser();
  if (user) {
    redirect(target);
  }

  return <AuthForm mode="register" nextPath={target} />;
}
