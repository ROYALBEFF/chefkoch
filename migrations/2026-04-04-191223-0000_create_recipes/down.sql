-- This file should undo anything in `up.sql`
ALTER TABLE "users" DROP COLUMN "registered_at";
ALTER TABLE "users" ADD COLUMN "registered_at" TIMESTAMP NOT NULL;

DROP TABLE IF EXISTS "recipes";
