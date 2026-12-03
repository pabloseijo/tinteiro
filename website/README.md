# Tinteiro documentation

Run `npm ci` in this directory, then `npm start` for the English development site. Use `npm start -- --locale es` or `--locale gl` to preview a translation. Run `npm run build` and `npm run check:build` to check the generated pages and search index. Use `npm run serve` to preview the static build with all three languages.

The English guides live in `docs/`. Translated pages live in `i18n/<locale>/docusaurus-plugin-content-docs/current/`. Keep file names, explicit heading IDs and link targets aligned. The search index is built from the published guides. GitHub Actions checks documentation changes and deploys only `website/build` from `develop` to GitHub Pages.
