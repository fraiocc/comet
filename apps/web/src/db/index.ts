import { drizzle } from "drizzle-orm/postgres-js";
import postgres from "postgres";

import * as schema from "./schema";

const connectionString = process.env.DATABASE_URL;

if (!connectionString) {
  throw new Error("DATABASE_URL environment variable is required");
}

const globalForDb = globalThis as unknown as {
  cometPgClient?: ReturnType<typeof postgres>;
};

const client =
  globalForDb.cometPgClient ??
  postgres(connectionString, {
    prepare: false,
    max: 10,
    idle_timeout: 20,
    connect_timeout: 10,
  });

if (process.env.NODE_ENV !== "production") {
  globalForDb.cometPgClient = client;
}

export const db = drizzle(client, { schema });
