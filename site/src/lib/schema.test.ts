import { test } from "node:test";
import assert from "node:assert/strict";
import { structuredData } from "./schema.ts";
import { TEAM } from "./credits.ts";

test("authorship is the team, not one person", () => {
  const d = structuredData("v1.2.3");
  JSON.parse(JSON.stringify(d));
  const [org, team, app] = d["@graph"] as any[];
  assert.equal(org.founder.name, "LunaRBX");
  assert.equal(app.author["@id"], team["@id"]);
  assert.equal(app.softwareVersion, "1.2.3");
  assert.ok(app.contributor.length > 1);
  for (const p of app.contributor) assert.equal(p.url, undefined);
  assert.equal(app.contributor.length, TEAM.length);
});
