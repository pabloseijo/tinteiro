const repository = "https://github.com/pabloseijo/tinteiro";

export default {
  title: "Tinteiro",
  favicon: "img/tinteiro.png",
  url: "https://pabloseijo.github.io",
  baseUrl: "/tinteiro/",
  trailingSlash: true,
  onBrokenLinks: "throw",
  onBrokenAnchors: "throw",
  markdown: { hooks: { onBrokenMarkdownLinks: "throw" } },
  i18n: {
    defaultLocale: "en",
    locales: ["en", "es", "gl"],
    localeConfigs: {
      en: { label: "English" },
      es: { label: "Español" },
      gl: { label: "Galego" },
    },
  },
  presets: [
    [
      "classic",
      {
        docs: {
          routeBasePath: "/",
          sidebarPath: "./sidebars.mjs",
          editUrl: repository + "/edit/develop/website/",
          editLocalizedFiles: true,
        },
        blog: false,
        theme: { customCss: "./src/custom.css" },
      },
    ],
  ],
  themes: [
    [
      "@easyops-cn/docusaurus-search-local",
      {
        hashed: true,
        language: ["en", "es"],
        docsRouteBasePath: "/",
        indexBlog: false,
        explicitSearchResultPath: true,
      },
    ],
  ],
  themeConfig: {
    colorMode: { respectPrefersColorScheme: true },
    navbar: {
      title: "Tinteiro",
      logo: { src: "img/tinteiro.png", alt: "" },
      items: [
        { type: "doc", docId: "index", label: "Guide", position: "left" },
        { to: "/templates/", label: "Templates", position: "left" },
        { to: "/ask/", label: "Ask", position: "left" },
        { type: "doc", docId: "releases", label: "Release notes", position: "left" },
        { type: "localeDropdown", position: "right" },
        { href: repository, label: "GitHub", position: "right" },
      ],
    },
  },
};
