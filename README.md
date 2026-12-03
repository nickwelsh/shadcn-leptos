# shadcn-leptos

Install editable shadcn/ui components in a Leptos 0.8 app. The registry includes 67 component families and compositions across the eight shadcn/Create styles. Components use lowercase Leptos builders, native HTML or Leptos Aria primitives, and one slotted `tailwind_variants::tv!` recipe per family.

## Install and initialize

Install the CLI from this checkout:

```sh
cargo install --locked --path .
```

In your Leptos app, paste a code from [shadcn/create](https://ui.shadcn.com/create). This example uses Mira, a zinc base, a blue theme, and Tabler icons.

```sh
shadcn-leptos init --preset b1a0RuodW
shadcn-leptos add button select
```

`init` also accepts a full Create URL. With no argument it prompts for a preset in a terminal and uses Nova/Lucide by default. It writes the resolved settings to `components.json` and adds light and dark tokens, typography, radii, and a Rust source path to your Tailwind v4 entry. Font faces load from Fontsource via jsDelivr. The installer also wires in the shared Create utilities and animation styles from local files. Existing imports of the upstream packages are supported.

Use `--css assets/app.css` to select a stylesheet and `--package my-app` to select a workspace package. For a single-package cargo-leptos app, the installer wires the stylesheet into `package.metadata.leptos.tailwind-input-file`. With another build tool, use its existing Tailwind v4 entry or connect the newly created `style/tailwind.css` to its asset build. For example, Trunk supports `<link data-trunk rel="tailwind-css" href="style/tailwind.css">` with the Tailwind v4 tool configured.

The registry includes Nova, Vega, Maia, Lyra, Mira, Luma, Sera, and Rhea. Preset codes select the visual design. The generated Rust implementation always uses the Aria component family. Component source lives under `components/ui` next to your crate entry point.

## Add components

```sh
shadcn-leptos list
shadcn-leptos add card badge date-picker
shadcn-leptos add --all
```

`list` works outside a project. `add date-picker` also installs Calendar and Popover. Repeating an installation preserves your component source, icon constants, and existing Cargo dependency choices. Use kebab-case names on the command line and snake_case modules in Rust, such as `date-picker` and `components::ui::date_picker`.

## Use the components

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

The lowercase functions are this library’s builder entry points. Configure the props, then finish Button with `.child(...)` or Select with `.options(...)`. The result can be returned directly or passed to an element’s `.child(...)`. Button accepts a tuple for multiple children, such as `.child((icon, "Save"))`. `Button` and `Select` also work as component tags inside `view!`. [Leptos view builder syntax](https://book.leptos.dev/view/builder.html#using-components-with-the-builder-syntax)

Button exposes the six upstream variants and eight sizes. Select supports default and small triggers, controlled or uncontrolled selection, disabled options, keyboard navigation, label type-ahead, focus restoration, and a named form value. Its `id` stays stable across server rendering and hydration. Give each option a unique value.

Build a compound component by nesting views directly. Tabs takes a stable group ID and an accessible label. It scopes tab and panel IDs to that group.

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

The Rust compositions have their own APIs. Chart renders SVG bar, line, area, and pie charts. Data Table supports string filtering, column sorting, and pagination. Toast and Sonner share the Leptos Aria toast queue. Supply a closure to `toaster().children(...)` when calling `use_toast_queue()` inside the notification region.

## Change an icon

Adding only Button installs no icons. Adding Select creates two constants in `components/ui/icons.rs`, prepares the matching assets in the package's `icons/` directory, and enables Iconify's offline mode. Edit a constant to change that role throughout the component.

```rust
pub(super) const SELECT_TRIGGER: &str = svg!("tabler:chevron-down");
```

After changing to a new icon, run `ICONIFY_PREPARE=true cargo check` with the app's normal feature flags and include the prepared SVG in version control. Subsequent builds read it locally. Adding another component appends its missing role constants and reuses any SVG assets already installed. Repeating `add` preserves component and icon edits. [Iconify offline mode](https://docs.rs/iconify/0.3.1/iconify/#-offline-mode)

## Verification

`cargo test --locked` checks preset installation, workspace selection, source preservation, and generation for all eight styles and five icon families. The browser fixture starts as a fresh Leptos package, installs components with the CLI, renders on the server, compiles a hydration build and Tailwind CSS, and exercises the hydrated controls in Chromium, including keyboard navigation, menus and dialogs, combobox selection, notifications, date selection, resizing, questionnaire submission, and table filtering.

To repeat the browser check, install the `wasm32-unknown-unknown` target, make a matching `wasm-bindgen` CLI available (0.2.129 for the pinned Aria dependencies), then run:

```sh
npm install --prefix tests
(cd tests && npx playwright install chromium)
bash tests/browser.sh
```

Registry data and license details are in [registry/README.md](registry/README.md).
