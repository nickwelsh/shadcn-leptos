# shadcn-leptos

Install editable UI components in a Leptos 0.8 app. The registry includes 67 component families and compositions across eight shadcn/Create styles and the Intent UI preset. Use PascalCase component tags in `view!` or lowercase Leptos builders. Both use the same native HTML or Leptos Aria primitives and Tailwind recipes.

## Install and initialize

Install the CLI with Rust 1.89 or newer:

```sh
cargo install --locked shadcn-leptos-cli --version 0.3.0
```

To build from a checkout instead, run `cargo install --locked --path .`.

In your Leptos app, paste a code from [shadcn/create](https://ui.shadcn.com/create). This example uses Mira, a zinc base, a blue theme, and Tabler icons.

```sh
shadcn-leptos init --preset b1a0RuodW
shadcn-leptos add button select
```

`init` also accepts a full Create URL. With no argument it prompts for a preset in a terminal and uses Nova/Lucide by default. It writes the resolved settings to `components.json` and adds light and dark tokens, typography, radii, and a Rust source path to your Tailwind v4 entry. Font faces load from Fontsource via jsDelivr. The installer also wires in the shared Create utilities and animation styles from local files. Existing imports of the upstream packages are supported.

Use `--css assets/app.css` to select a stylesheet and `--package my-app` to select a workspace package. For a single-package cargo-leptos app, the installer wires the stylesheet into `package.metadata.leptos.tailwind-input-file`. With another build tool, use its existing Tailwind v4 entry or connect the newly created `style/tailwind.css` to its asset build. For example, Trunk supports `<link data-trunk rel="tailwind-css" href="style/tailwind.css">` with the Tailwind v4 tool configured.

The registry includes Nova, Vega, Maia, Lyra, Mira, Luma, Sera, and Rhea. Preset codes select the visual design. The generated Rust implementation always uses the Aria component family. Component source lives under `components/ui` next to your crate entry point.

For [Intent UI](https://intentui.com), run these commands in your Leptos 0.8 app with Tailwind CSS v4:

```sh
shadcn-leptos init --preset intent-ui
shadcn-leptos add button select
```

The preset installs Intent UI's light and dark theme and adapts 12 component families, using the same Rust component APIs. The other 55 families use Nova recipes with the Intent UI palette. Customize the theme in `shadcn-leptos/intent-ui.css` beside your Tailwind entry.

## Add components

```sh
shadcn-leptos list
shadcn-leptos add card badge date-picker
shadcn-leptos add --all
```

`list` works outside a project. `add date-picker` also installs Calendar and Popover. Repeating an installation preserves your component source, icon constants, and existing Cargo dependency choices. Use kebab-case names on the command line and snake_case modules in Rust, such as `date-picker` and `components::ui::date_picker`.

## Use the components

Use PascalCase tags from the same `components::ui` modules as the builders. Compound components accept nested tags: for example, `DialogTrigger` and `DialogClose` share their enclosing `Dialog`'s open state.

```rust
use crate::components::ui::{
    card::{Card, CardContent, CardHeader, CardTitle},
    dialog::{Dialog, DialogClose, DialogContent, DialogTitle, DialogTrigger},
    select::{Select, SelectItem},
};
use leptos::prelude::*;

pub fn settings() -> impl IntoView {
    view! {
        <Card class="max-w-sm">
            <CardHeader><CardTitle>"Settings"</CardTitle></CardHeader>
            <CardContent>
                <Dialog>
                    <DialogTrigger>"Edit preferences"</DialogTrigger>
                    <DialogContent label="Preferences">
                        <DialogTitle>"Preferences"</DialogTitle>
                        <Select id="timezone" label="Time zone" default_value="utc">
                            <SelectItem slot value="utc" label="UTC"/>
                            <SelectItem slot value="local" label="Local time"/>
                        </Select>
                        <DialogClose>"Done"</DialogClose>
                    </DialogContent>
                </Dialog>
            </CardContent>
        </Card>
    }
}
```

When moving from React, use `snake_case` props, Rust enum variants (`variant=ButtonVariant::Outline`), and signals for reactive values. Use `Callback::new(...)` for typed change callbacks, `on:click` for a DOM event, and `attr:id`, `attr:href`, or `attr:aria-label` for attributes that aren't component props. Use `class` where the tag exposes it. These attributes attach to the rendered root, so use a concrete part rather than a provider when you need a DOM target.

Some components generate their own trigger, popup, or items. Dropdown Menu and Popover take the trigger's accessible `label` and nest the popup body. Context Menu and Hover Card take a `trigger` view as a prop (`trigger=view! { … }.into_any()`). Sheet, Drawer, and Alert Dialog take an explicit `RwSignal<bool>` for their open state. Data Table, Chart, Carousel, and Resizable accept typed collections. Select accepts either `SelectItem` slots or its existing `options`/`entries` props. Stable IDs and accessible labels are explicit where the widget needs them. These are the Rust registry's APIs; the tags do not add React's `asChild` or upstream parts that the registry does not implement.

New installs include the tags. The CLI preserves existing component files, so rerunning `add` won't overwrite a customized builder-only file to add its tags. See the [compile-tested catalog](tests/fixture/src/view_catalog.rs) for one `view!` example per family.

### Builder syntax

```rust
use crate::components::ui::{
    button::{button, ButtonSize, ButtonVariant},
    select::{select, SelectOption},
};
use leptos::{html, prelude::*};

pub fn fruit_picker() -> impl IntoView {
    let selected = RwSignal::new(String::new());

    html::div()
        .child(
            select("fruit", "Fruit")
                .name("fruit")
                .placeholder("Choose a fruit")
                .on_change(move |key| selected.set(key))
                .options([
                    SelectOption::new("apple", "Apple"),
                    SelectOption::new("pear", "Pear"),
                ]),
        )
        .child(
            button()
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .child("Save"),
        )
}
```

The lowercase functions are this library’s builder entry points. Configure the props, then finish Button with `.child(...)` or Select with `.options(...)`. The result can be returned directly or passed to an element’s `.child(...)`. Button accepts a tuple for multiple children, such as `.child((icon, "Save"))`. Use `{builder_result}` to embed an existing builder view or an advanced configuration inside `view!`. [Leptos view builder syntax](https://book.leptos.dev/view/builder.html#using-components-with-the-builder-syntax)

Button exposes the six upstream variants and eight sizes. Use `.href(...)` for a native anchor; omitting it preserves button semantics. Select supports default and small triggers, controlled or uncontrolled selection, disabled options, keyboard navigation, label type-ahead, focus restoration, and named form values. Its `id` stays stable across server rendering and hydration. Give each option a unique value. Use `SelectItem` for grouped or rich entries and `.multiple(true)` for multiple selection.

Build a compound component by nesting views directly. Tabs takes a stable group ID and an accessible label. It scopes tab and panel IDs to that group. By default, only the selected panel is mounted; `.keep_mounted(true)` preserves hidden panel state. Use `.child(...)` for cloneable tab content and `.children(|| ...)` to construct fresh controls or non-cloneable views each time the panel opens. Controlled builders request changes through callbacks and leave acceptance to the parent signal.

```rust
use crate::components::ui::{
    card::{card, card_content, card_header, card_title, CardSize},
    tabs::{tab, tabs, TabsVariant},
};
use leptos::prelude::*;

pub fn settings() -> impl IntoView {
    card().size(CardSize::Sm).child((
        card_header().child(card_title().child("Settings")),
        card_content().child(
            tabs("settings", "Settings").variant(TabsVariant::Line).items([
                tab("account", "Account").child("Account preferences"),
                tab("billing", "Billing").child("Billing preferences"),
            ]),
        ),
    ))
}
```

Structural parts such as `card_header()`, `input()`, and `table_cell()` return native Leptos element builders. Configurable leaf controls finish with `.render()`, for example `slider().label("Volume").default_value(25.).render()`. Collection builders accept their data with methods such as `carousel("Photos").slides(photos)` or `data_table("People", ["Name", "City"]).rows(rows)`. The integration fixture contains runnable examples for the entire catalog. [Catalog examples](tests/fixture/src/catalog.rs)

The Rust compositions have their own APIs. Chart renders SVG bar, line, area, and pie charts, including configured series and custom legends. Data Table supports string filtering, column sorting, pagination, row selection, column visibility, custom cells, and row actions. Table and Data Table share `TableSelectionMode` and selected-key callbacks; import `table::TableExt` to configure a native table. Rows use `data-row-key`, and sortable headings use `data-column-key` with `data-sortable`.

Toast and Sonner share this registry's injectable notification manager and pausable queue. Supply a closure to `toaster().children(...)` when calling this module's `use_toast_queue()` inside the notification region. The queue retains the public methods of Leptos Aria's queue, but it is a separate Rust type so it can pause expiry and update keyed notices in place. Do not mix it with `leptos_aria_toast::ToastRegionContext`.

Runnable public-API recipes cover [forms, anchors, and table selection](tests/parity/everyday-api.cjs), [controlled state and composition](tests/parity/state-api.cjs), [searchable collections](tests/parity/collection-api.cjs), [dates, OTP, and questionnaires](tests/parity/date-api.cjs), [popup placement and modal layers](tests/parity/overlay-api.cjs), [navigation and notifications](tests/parity/navigation-api.cjs), [data and layout controllers](tests/parity/layout-api.cjs), and [presentation parts](tests/parity/presentation-api.cjs). Each recipe pairs the Rust builder with its pinned upstream counterpart and exercises it through a fresh CLI install.

## Change an icon

Adding only Button installs no icons. Adding Select creates its trigger, selection, search, and scroll-arrow constants in `components/ui/icons.rs`, prepares the matching assets in the package's `icons/` directory, and enables Iconify's offline mode. Edit a constant to change that role throughout the component.

```rust
pub(super) const SELECT_TRIGGER: &str = svg!("tabler:chevron-down");
```

After changing to a new icon, run `ICONIFY_PREPARE=true cargo check` with the app's normal feature flags and include the prepared SVG in version control. Subsequent builds read it locally. Adding another component appends its missing role constants and reuses any SVG assets already installed. Repeating `add` preserves component and icon edits. [Iconify offline mode](https://docs.rs/iconify/0.3.1/iconify/#-offline-mode)

## Verification

`cargo test --locked` checks preset installation, workspace selection, source preservation, and generation for all eight styles and five icon families. `bash tests/check-components.sh` checks the `view!` catalog on the server and for WASM hydration, then compiles each component as the only requested install so `add --all` cannot hide a missing dependency. The browser fixture starts as a fresh Leptos package, installs components with the CLI, renders on the server, compiles a hydration build and Tailwind CSS, and exercises the hydrated controls in Chromium, including keyboard navigation, menus and dialogs, combobox selection, notifications, date selection, resizing, questionnaire submission, and table filtering.

To repeat the browser check, install the `wasm32-unknown-unknown` target, make a matching `wasm-bindgen` CLI available (0.2.129 for the pinned Aria dependencies), then run:

```sh
npm ci --prefix tests
(cd tests && npx playwright install chromium)
bash tests/browser.sh
bash tests/browser.sh intent-ui
```

`INTENT_JOBS=4 bash tests/intent-parity.sh` compares a freshly installed Intent UI preset with the pinned React Intent UI source in Chromium. It covers the families with Intent UI recipe overrides, in light and dark mode at desktop and narrow widths. It reports exact pixel matches and saves differing screenshot pairs and `results.json` under `target/parity/results/chromium/intent-ui/`. Set `INTENT_SAVE_MATCHES=1` to also save matching pairs, or `CHROME_BIN` to use an installed Chrome executable instead of Playwright's bundled Chromium.

`bash tests/parity.sh` compares fresh CLI installs with a checksum-pinned shadcn checkout **in the same browser**. It runs every catalog family in all eight styles, with Lucide icons, Inter, and the neutral theme, in light and dark mode. Chromium is the default. To run one style in Firefox, for example:

```sh
PARITY_BROWSER=firefox bash .agents/setup
PARITY_BROWSER=firefox bash tests/parity.sh mira
```

Set `PARITY_BROWSER=webkit` for Playwright WebKit or `PARITY_BROWSER=safari` for **desktop Safari on macOS**. For Safari, enable Remote Automation (`sudo safaridriver --enable`) first. The three Playwright browsers exercise the shared keyboard, pointer and open-state checks; only Chromium can inject the trusted multi-step touch swipe. Native Safari uses Apple's WebDriver to compare every fixture and separately exercise dialog dismissal/focus return and tab selection/form submission. WebKit results are not Safari results. Set `PARITY_FAMILIES=tabs,toggle-group` to narrow a local run.

On Linux, Playwright Firefox 159 and WebKit 27.2 deliver trusted `Shift+F10` and `ContextMenu` keys without emitting the native `contextmenu` event used by the pinned reference. The suite reports that reference OS-key behavior as `UNVERIFIED`; it does not synthesize the event or claim keyboard parity for that path. Rust must still open its ContextMenu from trusted `Shift+F10`, dismiss with Escape, and restore keyboard focus. Both implementations must pass the same pointer opening, prefix selection, Escape dismissal, return-focus assertions, and exact pixel comparisons. Chromium retains the reference keyboard assertion as well.

CI builds each style once on the GitHub runner, then runs Chromium, Firefox, and WebKit in parallel in the matching Playwright image. The image includes the browsers, fonts, and system libraries; jobs do not install them through apt. All three browsers must pass. Native Safari and mobile browsers are outside CI. To reproduce one style locally:

```sh
bash .agents/setup
(cd tests && npx playwright install --with-deps firefox webkit)
PARITY_BROWSER=desktop bash tests/parity.sh nova
```

The reference builds shadcn’s TSX with its own style transformer, initialized global stylesheet, and neutral color tokens. The Leptos page uses its installed stylesheet, server-rendered HTML, and real WASM hydration. Paired fixtures in [`tests/parity`](tests/parity) specify the same content for both APIs. A difference of even one pixel fails the comparison. Failures write `expected.png` (shadcn) and `actual.png` (Leptos) under `target/parity/results/<browser>/<style>/<mode>/<family>/<case>/`. Fix the differing state rather than updating a baseline. GitHub Actions retains the failing images for each style.

These checks cover the named cases, not every possible composition, browser, font, or animation. The harness checks the installed light and dark color tokens against shadcn’s neutral palette before rendering. Both pages use the same font. CI also compares the SVG artwork for all component icon roles against all five upstream libraries. Set `PARITY_ICONS=tabler` (or `hugeicons`, `phosphor`, `remixicon`) to run browser comparisons with another icon library. The data table and date picker compare compositions of upstream parts; they have no standalone upstream registry file.

## License

The project's own code is available under the [MIT license](LICENSE). Bundled shadcn styles, animation styles and icon assets retain their third-party licenses, which the installer copies into your application. Registry data and third-party license details are in [registry/README.md](registry/README.md).
