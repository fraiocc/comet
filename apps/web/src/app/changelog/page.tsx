import { getTranslations } from "next-intl/server";

import { ChangelogFeed, type ChangelogRelease } from "@/components/ChangelogFeed";
import { Footer } from "@/components/Footer";
import { Navbar } from "@/components/Navbar";
import { getSessionUser } from "@/lib/auth";

export default async function ChangelogPage() {
  const t = await getTranslations("changelog");
  const user = await getSessionUser();

  const releases: ChangelogRelease[] = [
    {
      id: "web-0-4-6",
      product: "web",
      version: t("w10Version"),
      date: t("w10Date"),
      month: t("w10Month"),
      year: t("w10Year"),
      title: t("w10Title"),
      summary: t("w10Summary"),
      features: [
        { title: t("w10Feat1Title"), desc: t("w10Feat1Desc") },
        { title: t("w10Feat2Title"), desc: t("w10Feat2Desc") },
      ],
    },
    {
      id: "cli-0-5-3",
      product: "cli",
      version: t("c10Version"),
      date: t("c10Date"),
      month: t("c10Month"),
      year: t("c10Year"),
      title: t("c10Title"),
      summary: t("c10Summary"),
      features: [
        { title: t("c10Feat1Title"), desc: t("c10Feat1Desc") },
        { title: t("c10Feat2Title"), desc: t("c10Feat2Desc") },
      ],
    },
    {
      id: "web-0-4-5",
      product: "web",
      version: t("w9Version"),
      date: t("w9Date"),
      month: t("w9Month"),
      year: t("w9Year"),
      title: t("w9Title"),
      summary: t("w9Summary"),
      features: [
        { title: t("w9Feat1Title"), desc: t("w9Feat1Desc") },
        { title: t("w9Feat2Title"), desc: t("w9Feat2Desc") },
      ],
    },
    {
      id: "cli-0-5-2",
      product: "cli",
      version: t("c9Version"),
      date: t("c9Date"),
      month: t("c9Month"),
      year: t("c9Year"),
      title: t("c9Title"),
      summary: t("c9Summary"),
      features: [
        { title: t("c9Feat1Title"), desc: t("c9Feat1Desc") },
        { title: t("c9Feat2Title"), desc: t("c9Feat2Desc") },
      ],
    },
    {
      id: "web-0-4-4",
      product: "web",
      version: t("w8Version"),
      date: t("w8Date"),
      month: t("w8Month"),
      year: t("w8Year"),
      title: t("w8Title"),
      summary: t("w8Summary"),
      features: [
        { title: t("w8Feat1Title"), desc: t("w8Feat1Desc") },
        { title: t("w8Feat2Title"), desc: t("w8Feat2Desc") },
      ],
    },
    {
      id: "cli-0-5-1",
      product: "cli",
      version: t("c8Version"),
      date: t("c8Date"),
      month: t("c8Month"),
      year: t("c8Year"),
      title: t("c8Title"),
      summary: t("c8Summary"),
      features: [
        { title: t("c8Feat1Title"), desc: t("c8Feat1Desc") },
        { title: t("c8Feat2Title"), desc: t("c8Feat2Desc") },
      ],
    },
    {
      id: "web-0-4-3",
      product: "web",
      version: t("w7Version"),
      date: t("w7Date"),
      month: t("w7Month"),
      year: t("w7Year"),
      title: t("w7Title"),
      summary: t("w7Summary"),
      features: [
        { title: t("w7Feat1Title"), desc: t("w7Feat1Desc") },
        { title: t("w7Feat2Title"), desc: t("w7Feat2Desc") },
      ],
    },
    {
      id: "cli-0-5-0",
      product: "cli",
      version: t("c7Version"),
      date: t("c7Date"),
      month: t("c7Month"),
      year: t("c7Year"),
      title: t("c7Title"),
      summary: t("c7Summary"),
      features: [
        { title: t("c7Feat1Title"), desc: t("c7Feat1Desc") },
        { title: t("c7Feat2Title"), desc: t("c7Feat2Desc") },
        { title: t("c7Feat3Title"), desc: t("c7Feat3Desc") },
        { title: t("c7Feat4Title"), desc: t("c7Feat4Desc") },
      ],
    },
    {
      id: "web-0-4-2",
      product: "web",
      version: t("w6Version"),
      date: t("w6Date"),
      month: t("w6Month"),
      year: t("w6Year"),
      title: t("w6Title"),
      summary: t("w6Summary"),
      features: [
        { title: t("w6Feat1Title"), desc: t("w6Feat1Desc") },
        { title: t("w6Feat2Title"), desc: t("w6Feat2Desc") },
      ],
    },
    {
      id: "cli-0-4-2",
      product: "cli",
      version: t("c6Version"),
      date: t("c6Date"),
      month: t("c6Month"),
      year: t("c6Year"),
      title: t("c6Title"),
      summary: t("c6Summary"),
      features: [
        { title: t("c6Feat1Title"), desc: t("c6Feat1Desc") },
        { title: t("c6Feat2Title"), desc: t("c6Feat2Desc") },
      ],
    },
    {
      id: "web-0-4-1",
      product: "web",
      version: t("w5Version"),
      date: t("w5Date"),
      month: t("w5Month"),
      year: t("w5Year"),
      title: t("w5Title"),
      summary: t("w5Summary"),
      features: [
        { title: t("w5Feat1Title"), desc: t("w5Feat1Desc") },
        { title: t("w5Feat2Title"), desc: t("w5Feat2Desc") },
      ],
    },
    {
      id: "cli-0-4-1",
      product: "cli",
      version: t("c5Version"),
      date: t("c5Date"),
      month: t("c5Month"),
      year: t("c5Year"),
      title: t("c5Title"),
      summary: t("c5Summary"),
      features: [
        { title: t("c5Feat1Title"), desc: t("c5Feat1Desc") },
        { title: t("c5Feat2Title"), desc: t("c5Feat2Desc") },
      ],
    },
    {
      id: "web-0-4-0",
      product: "web",
      version: t("w4Version"),
      date: t("w4Date"),
      month: t("w4Month"),
      year: t("w4Year"),
      title: t("w4Title"),
      summary: t("w4Summary"),
      features: [
        { title: t("w4Feat1Title"), desc: t("w4Feat1Desc") },
        { title: t("w4Feat2Title"), desc: t("w4Feat2Desc") },
      ],
    },
    {
      id: "cli-0-4-0",
      product: "cli",
      version: t("c4Version"),
      date: t("c4Date"),
      month: t("c4Month"),
      year: t("c4Year"),
      title: t("c4Title"),
      summary: t("c4Summary"),
      features: [
        { title: t("c4Feat1Title"), desc: t("c4Feat1Desc") },
        { title: t("c4Feat2Title"), desc: t("c4Feat2Desc") },
      ],
    },
    {
      id: "web-0-3-0",
      product: "web",
      version: t("w3Version"),
      date: t("w3Date"),
      month: t("w3Month"),
      year: t("w3Year"),
      title: t("w3Title"),
      summary: t("w3Summary"),
      features: [
        { title: t("w3Feat1Title"), desc: t("w3Feat1Desc") },
        { title: t("w3Feat2Title"), desc: t("w3Feat2Desc") },
      ],
    },
    {
      id: "cli-0-3-0",
      product: "cli",
      version: t("c3Version"),
      date: t("c3Date"),
      month: t("c3Month"),
      year: t("c3Year"),
      title: t("c3Title"),
      summary: t("c3Summary"),
      features: [
        { title: t("c3Feat1Title"), desc: t("c3Feat1Desc") },
        { title: t("c3Feat2Title"), desc: t("c3Feat2Desc") },
      ],
    },
    {
      id: "web-0-2-0",
      product: "web",
      version: t("w2Version"),
      date: t("w2Date"),
      month: t("w2Month"),
      year: t("w2Year"),
      title: t("w2Title"),
      summary: t("w2Summary"),
      features: [
        { title: t("w2Feat1Title"), desc: t("w2Feat1Desc") },
        { title: t("w2Feat2Title"), desc: t("w2Feat2Desc") },
      ],
    },
    {
      id: "cli-0-2-0",
      product: "cli",
      version: t("c2Version"),
      date: t("c2Date"),
      month: t("c2Month"),
      year: t("c2Year"),
      title: t("c2Title"),
      summary: t("c2Summary"),
      features: [
        { title: t("c2Feat1Title"), desc: t("c2Feat1Desc") },
        { title: t("c2Feat2Title"), desc: t("c2Feat2Desc") },
      ],
    },
    {
      id: "cli-0-1-0",
      product: "cli",
      version: t("c1Version"),
      date: t("c1Date"),
      month: t("c1Month"),
      year: t("c1Year"),
      title: t("c1Title"),
      summary: t("c1Summary"),
      features: [
        { title: t("c1Feat1Title"), desc: t("c1Feat1Desc") },
        { title: t("c1Feat2Title"), desc: t("c1Feat2Desc") },
      ],
    },
    {
      id: "web-0-1-0",
      product: "web",
      version: t("w1Version"),
      date: t("w1Date"),
      month: t("w1Month"),
      year: t("w1Year"),
      title: t("w1Title"),
      summary: t("w1Summary"),
      features: [
        { title: t("w1Feat1Title"), desc: t("w1Feat1Desc") },
        { title: t("w1Feat2Title"), desc: t("w1Feat2Desc") },
      ],
    },
  ];

  return (
    <div className="min-h-screen">
      <Navbar username={user?.username} />

      <main className="mx-auto max-w-5xl px-6 pb-8 pt-16 sm:px-8 sm:pt-20">
        <ChangelogFeed releases={releases} />
      </main>

      <Footer />
    </div>
  );
}
