import { defineConfig } from "vitepress";

// Site published on GitHub Pages at https://orodrigue12.github.io/cyanoplan/.
// The demo (the complete example exported by `cyanoplan export`) is copied
// into dist/demo/ by the CI after the build.
export default defineConfig({
  lang: "fr-FR",
  title: "Cyanoplan",
  description: "Concevoir toute l'application avant la première ligne de code, en fichiers texte que les agents IA savent lire.",
  base: "/cyanoplan/",
  cleanUrls: true,
  lastUpdated: false,
  ignoreDeadLinks: [/\/demo\//],
  head: [["meta", { name: "theme-color", content: "#1f5f8b" }]],
  themeConfig: {
    nav: [
      { text: "Guide", link: "/guide/demarrage" },
      { text: "Référence", link: "/reference/commandes" },
      { text: "Démo", link: "/exemple" },
      { text: "Changements", link: "https://github.com/orodrigue12/cyanoplan/blob/main/CHANGELOG.md" },
    ],
    sidebar: [
      {
        text: "Guide",
        items: [
          { text: "Démarrage", link: "/guide/demarrage" },
          { text: "La méthode", link: "/guide/methode" },
          { text: "Profils de projet", link: "/guide/profils" },
          { text: "Les couches et leurs formats", link: "/guide/formats" },
          { text: "Traçabilité", link: "/guide/tracabilite" },
          { text: "Avancement et validation", link: "/guide/validation" },
          { text: "Le site de la conception", link: "/guide/site" },
          { text: "La garde et la CI", link: "/guide/garde" },
          { text: "Avec les agents IA", link: "/guide/agents" },
          { text: "Dans l'éditeur", link: "/guide/editeur" },
        ],
      },
      {
        text: "Référence",
        items: [
          { text: "Commandes", link: "/reference/commandes" },
          { text: "Vérifications", link: "/reference/verifications" },
          { text: "Configuration", link: "/reference/configuration" },
          { text: "Identifiants", link: "/reference/identifiants" },
          { text: "Serveur MCP", link: "/reference/mcp" },
          { text: "Décisions (ADR)", link: "/reference/adr" },
        ],
      },
      { text: "Exemple complet", link: "/exemple" },
    ],
    socialLinks: [{ icon: "github", link: "https://github.com/orodrigue12/cyanoplan" }],
    editLink: {
      pattern: "https://github.com/orodrigue12/cyanoplan/edit/main/website/:path",
      text: "Modifier cette page",
    },
    search: {
      provider: "local",
      options: {
        translations: {
          button: { buttonText: "Rechercher", buttonAriaLabel: "Rechercher" },
          modal: {
            noResultsText: "Aucun résultat pour",
            resetButtonTitle: "Effacer",
            footer: { selectText: "choisir", navigateText: "naviguer", closeText: "fermer" },
          },
        },
      },
    },
    outline: { label: "Sur cette page", level: [2, 3] },
    docFooter: { prev: "Page précédente", next: "Page suivante" },
    darkModeSwitchLabel: "Apparence",
    lightModeSwitchTitle: "Thème clair",
    darkModeSwitchTitle: "Thème sombre",
    sidebarMenuLabel: "Menu",
    returnToTopLabel: "Haut de page",
    langMenuLabel: "Langue",
    notFound: { title: "Page introuvable", quote: "Cette page n'existe pas ou a été déplacée.", linkText: "Retour à l'accueil" },
    footer: {
      message: "Publié sous licence MIT.",
      copyright: "Cyanoplan — The Software Design Blueprint Framework",
    },
  },
});
