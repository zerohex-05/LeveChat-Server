CREATE TABLE IF NOT EXISTS "users" (
    "id" serial NOT NULL, PRIMARY KEY ("id"),
    "username" text NOT NULL,
    "nickname" text NULL
);
