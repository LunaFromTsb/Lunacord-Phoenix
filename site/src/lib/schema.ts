// Structured data (schema.org JSON-LD) for every page: who Lunacord Phoenix's authors are.
// The people come from TEAM in credits.ts, the one list the credits page and README follow.

import { TEAM } from "./credits.ts";
import { SITE_BASE } from "../i18n.ts";

const SITE = `https://lunafromtsb.github.io${SITE_BASE}`;
const DISCORD_INVITE = "https://discord.gg/JCskCrHWRu";

export function structuredData(version?: string | null) {
  const people = TEAM.map((m) => ({ "@type": "Person", name: m.name }));
  const founder = people[0];
  const org = {
    "@type": "Organization",
    "@id": `${SITE}/#org`,
    name: "Lunacord Phoenix",
    url: SITE,
    logo: `${SITE}/favicon.svg`,
    sameAs: [DISCORD_INVITE],
    founder,
    member: people,
  };
  const team = {
    "@type": "Organization",
    "@id": `${SITE}/#team`,
    name: "Lunacord Phoenix team",
    url: `${SITE}/credits`,
    parentOrganization: { "@id": `${SITE}/#org` },
    member: people,
  };
  const app = {
    "@type": "SoftwareApplication",
    "@id": `${SITE}/#app`,
    name: "Lunacord Phoenix",
    url: SITE,
    applicationCategory: "CommunicationApplication",
    operatingSystem: "Windows",
    license: "https://www.gnu.org/licenses/gpl-3.0.html",
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
    downloadUrl: `${SITE}/download`,
    ...(version ? { softwareVersion: version.replace(/^v/, "") } : {}),
    author: { "@id": `${SITE}/#team` },
    publisher: { "@id": `${SITE}/#org` },
    contributor: people,
  };
  return { "@context": "https://schema.org", "@graph": [org, team, app] };
}
