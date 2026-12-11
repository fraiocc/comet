import { redirect } from "next/navigation";

import { DesktopAuthClient } from "@/components/DesktopAuthClient";
import { getSessionUser } from "@/lib/auth";

export default async function DesktopAuthPage({
  searchParams,
}: {
  searchParams: Promise<{ port?: string; state?: string }>;
}) {
  const { port, state } = await searchParams;
  const parsedPort = port ? Number(port) : NaN;
  const validPort = Number.isInteger(parsedPort) && parsedPort >= 1024 && parsedPort <= 65535;
  const validState = typeof state === "string" && state.length >= 16 && state.length <= 128;

  if (!validPort || !validState) {
    return (
      <DesktopAuthClient
        invalid
        username=""
        email={null}
        port={0}
        state=""
      />
    );
  }

  const user = await getSessionUser();
  if (!user) {
    const nextUrl = `/desktop-auth?port=${parsedPort}&state=${encodeURIComponent(state)}`;
    redirect(`/login?next=${encodeURIComponent(nextUrl)}`);
  }

  return (
    <DesktopAuthClient
      invalid={false}
      username={user.username}
      email={user.email}
      port={parsedPort}
      state={state}
    />
  );
}
