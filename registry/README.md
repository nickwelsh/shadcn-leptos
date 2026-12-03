# Registry sources

The preset field order, v1 chart color migration, theme palettes, font definitions, and menu transforms follow shadcn/ui revision `c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7`. The class lists in `styles.json` were imported from the official compiled Aria registry at `https://ui.shadcn.com/r/styles/aria-{style}/{component}.json`. The selected classes are substituted into a single Rust recipe in each installed component. [Upstream source](https://github.com/shadcn-ui/ui/tree/c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7)

To refresh the snapshots, collect `packages/registry/src/preset/preset.ts`, `apps/v4/registry/themes.ts`, `apps/v4/lib/font-definitions.ts`, and `packages/registry/src/transformers/transform-menu.ts` by basename in one directory. Save each published item into that directory as `{style}-{component}.json`. Use the matching Base registry for Menubar, Navigation Menu, and Toast. Data Table, Date Picker, and Typography are documented compositions. Run `python3 tools/import-registry.py DIRECTORY` with TypeScript available to Node (locally installed or on `NODE_PATH`), then review the changes. The importer reads JSX class expressions and CVA definitions, looks up the slots referenced by the Rust templates, and translates state selectors where the Rust primitive uses different attributes. A missing referenced slot fails the import.

Register a new family with its template, crates, component dependencies, and icon roles in [the catalog](../src/catalog.rs). The installer walks the dependency list and embeds only the requested templates and roles in the consuming project.

`icons.json` maps component icon roles to artwork in each supported Iconify collection. Its filenames use Iconify 0.3.1's offline format, including the first eight BLAKE3 digest bytes of the default SVG request URL (with the empty query string). Each installed app receives the selected SVGs and their license. [Iconify collections](https://github.com/iconify/icon-sets/blob/master/collections.md)


The shared Tailwind variants and utilities in `css/utilities.css` come from the same upstream revision. Save shadcn’s published `tailwind.css` alongside the input snapshots when refreshing the registry. `css/animations.css` is the distribution stylesheet from tw-animate-css 1.4.0. The CLI installs both stylesheets and their licenses in apps that use the offline registry.
