CREATE TABLE IF NOT EXISTS "users" (
    "id" serial NOT NULL, PRIMARY KEY ("id"),
    "username" text NOT NULL,
    "nickname" text NULL
);

CREATE TABLE IF NOT EXISTS "credentials" (
    "uid" integer NOT NULL,
    "hash" text NOT NULL,
    "changed" timestamp NOT NULL
);
