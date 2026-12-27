// The credits page: the team and thanks, in English and Russian.

import type { Lang } from "../i18n";

type Text = Record<Lang, string>;

export interface Link {
  label: string;
  href: string;
}

export interface Member {
  name: string;
  role: Text;
  /** What this person works on in Lunacord Phoenix. */
  area: Text;
  handle?: string;
  links: Link[];
}

export const GROUP_LINKS: Link[] = [
  { label: "Luna · GitHub", href: "https://github.com/LunaFromTsb/Lunacord-Phoenix" },
];

/** The contact block's label for the person who answers mail: a founder, not the only developer. */
export const FOUNDER_ROLE: Text = { en: "Founder / maintainer", ru: "Основатель, мейнтейнер" };

export const TEAM: Member[] = [
  {
    name: "Luna",
    role: { en: "Founder, main developer", ru: "Основатель, главный разработчик" },
    area: {
      en: "Reverse engineering of Phoenix, the Plugin API, security and releases.",
      ru: "Реверс Phoenix, Plugin API, безопасность и релизы.",
    },
    handle: "xaronplayz9624",
    links: [],
  },
  {
    name: "Withermind",
    role: { en: "Tester", ru: "Тестировщик" },
    area: {
      en: "A tester for Lunacord Phoenix.",
      ru: "Тестировщик Lunacord Phoenix.",
    },
    handle: "guideofchroma",
    links: [],
  },
  {
    name: "Arbaz",
    role: { en: "Logo designer", ru: "Дизайнер логотипа" },
    area: {
      en: "The logo designer for Lunacord Phoenix.",
      ru: "Дизайнер логотипа Lunacord Phoenix.",
    },
    handle: "man3400",
    links: [],
  },
];

/** The line under the team: everyone else who contributed, with the GitHub contributors list. */
export const OTHERS: Text = {
  en: "And everyone else who has contributed to the project",
  ru: "И все остальные, кто внёс вклад в проект",
};
export const CONTRIBUTORS = "https://github.com/LunaFromTsb/Lunacord-Phoenix/graphs/contributors";

export const HELPED: Record<Lang, string[]> = {
  en: [
    "coffee (industrial amounts)",
    "no sleep",
    "Ghidra, all 11,300 correlations of it",
    "that one green test",
    "one `git add -A` we don't talk about",
  ],
  ru: [
    "кофе (промышленными объёмами)",
    "недосып",
    "Ghidra и все её 11 300 сопоставлений",
    "тот самый зелёный тест",
    "один `git add -A`, о котором мы не говорим",
  ],
};

export const THANKS: { name: string; href: string; text: Text }[] = [
  {
    name: "Vencord",
    href: "https://vencord.dev",
    text: {
      en: "Plugin names, settings and parts of the plugin code come from Vencord and its plugin authors, with attribution (GPL-3.0).",
      ru: "Названия плагинов, настройки и часть кода плагинов взяты у Vencord и авторов его плагинов, с указанием авторства (GPL-3.0).",
    },
  },
  {
    name: "Zed · GPUI",
    href: "https://github.com/zed-industries/zed",
    text: {
      en: "The open-source UI framework Phoenix is built on; a reference build of it is how we read Phoenix.",
      ru: "Открытый UI-фреймворк, на котором построен Phoenix; по его эталонной сборке мы читаем Phoenix.",
    },
  },
  {
    name: "PDSTheme",
    href: "https://github.com/PrikolProvider/PDSTheme",
    text: {
      en: "PrikolProvider's theme editor: its CSS generator, presets and palette randomizer are ported into Lunacord Phoenix's setup (MIT).",
      ru: "Редактор тем от PrikolProvider: его генератор CSS, пресеты и случайные палитры перенесены в установщик Lunacord Phoenix (MIT).",
    },
  },
  {
    name: "Wasmtime",
    href: "https://wasmtime.dev",
    text: {
      en: "The Bytecode Alliance runtime that keeps third-party plugins in their sandbox.",
      ru: "Рантайм Bytecode Alliance, который держит сторонние плагины в песочнице.",
    },
  },
  {
    name: "minisign",
    href: "https://jedisct1.github.io/minisign/",
    text: {
      en: "Signs every release, so an installed Lunacord Phoenix only takes updates from us.",
      ru: "Подписывает каждый релиз, поэтому установленный Lunacord Phoenix принимает обновления только от нас.",
    },
  },
];
