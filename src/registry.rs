use anyhow::{Context, Result};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, value};

use crate::{
    preset::{INTENT_UI, Preset},
    project::Edits,
};

type Styles = BTreeMap<String, BTreeMap<String, String>>;
#[derive(Deserialize)]
struct Icon {
    id: String,
    file: String,
    svg: String,
}

struct Package {
    name: &'static str,
    version: &'static str,
    features: &'static [&'static str],
}

const fn package(
    name: &'static str,
    version: &'static str,
    features: &'static [&'static str],
) -> Package {
    Package {
        name,
        version,
        features,
    }
}

const fn aria(name: &'static str) -> Package {
    package(name, "0.1.3", &[])
}

struct Component {
    name: &'static str,
    template: &'static str,
    crates: &'static [Package],
    requires: &'static [&'static str],
    icons: &'static [&'static str],
}

macro_rules! component {
    ($name:literal, $crates:expr, $requires:expr, $icons:expr) => {
        Component {
            name: $name,
            template: include_str!(concat!("../registry/templates/", $name, ".rs")),
            crates: $crates,
            requires: $requires,
            icons: $icons,
        }
    };
}
const CATALOG: &[Component] = include!("catalog.rs");

// Implementation modules are installed only through the public components.
const SUPPORT: &[Component] = &[
    component!(
        "menu-support",
        &[
            aria("leptos_aria_list_box"),
            aria("leptos_aria_menu"),
            aria("leptos_aria_utils")
        ],
        &["preview-portal"],
        &[]
    ),
    component!(
        "preview-portal",
        &[package(
            "web-sys",
            "0.3",
            &[
                "ResizeObserver",
                "DomRect",
                "NodeList",
                "CssStyleDeclaration"
            ]
        )],
        &[],
        &[]
    ),
];

pub fn names() -> impl Iterator<Item = &'static str> {
    CATALOG.iter().map(|item| item.name)
}

fn render(
    component: &Component,
    preset: &Preset,
    choices: &BTreeMap<String, String>,
) -> Result<String> {
    let mut output = String::new();
    let mut rest = component.template;
    while let Some((before, tail)) = rest.split_once("{{") {
        let (slot, after) = tail
            .split_once("}}")
            .context("unclosed style placeholder")?;
        let (slot, scope) = slot.split_once('|').unwrap_or((slot, ""));
        output.push_str(before);
        let intent = preset.fields["style"] == INTENT_UI;
        if slot == "intent_ui" {
            output.push_str(if intent { "true" } else { "false" });
            rest = after;
            continue;
        }
        let mut classes = choices
            .get(slot)
            .with_context(|| format!("missing {} style for {slot}", preset.fields["style"]))?
            .clone();
        let menu = &preset.fields["menuColor"];
        classes = classes
            .replace(
                "cn-menu-target",
                if menu.starts_with("inverted") {
                    "dark"
                } else {
                    ""
                },
            )
            .replace(
                "cn-menu-translucent",
                if menu.ends_with("translucent") {
                    include_str!("../registry/translucent.txt").trim()
                } else {
                    ""
                },
            );
        if slot == "select.popup" {
            // SelectContent centers the popup when its minimum width exceeds the trigger.
            classes = classes
                .split_whitespace()
                .filter(|v| !matches!(*v, "relative" | "w-(--trigger-width)"))
                .collect::<Vec<_>>()
                .join(" ");
            classes.push_str(" fixed [position-anchor:--select-trigger] [position-area:bottom_span-all] [justify-self:anchor-center] [position-try-fallbacks:flip-block] my-1 w-[anchor-size(width)] max-h-72");
        }
        // The fork exposes focused and disabled as boolean-valued attributes.
        classes = classes
            .replace("data-focused:", "data-[focused=true]:")
            .replace("data-disabled:", "aria-disabled:");
        classes = classes.replace(
            "cn-rtl-flip",
            if preset.rtl { "rtl:-scale-x-100" } else { "" },
        );
        if preset.rtl {
            classes = classes
                .split_whitespace()
                .map(|c| {
                    let (prefix, utility) =
                        c.rsplit_once(':').map_or(("", c), |(variant, utility)| {
                            (&c[..variant.len() + 1], utility)
                        });
                    let logical = [
                        ("text-left", "text-start"),
                        ("text-right", "text-end"),
                        ("pr-", "pe-"),
                        ("pl-", "ps-"),
                        ("right-", "end-"),
                        ("left-", "start-"),
                    ]
                    .into_iter()
                    .find_map(|(from, to)| utility.strip_prefix(from).map(|v| format!("{to}{v}")));
                    format!("{prefix}{}", logical.as_deref().unwrap_or(utility))
                })
                .collect::<Vec<_>>()
                .join(" ");
        }
        if !scope.is_empty() {
            classes = classes
                .split_whitespace()
                .map(|c| format!("{scope}{c}"))
                .collect::<Vec<_>>()
                .join(" ");
        }
        output.push_str(&classes.replace('\\', "\\\\").replace('\"', "\\\""));
        rest = after;
    }
    output.push_str(rest);
    Ok(output)
}

fn resolve(
    name: &str,
    installed: &mut BTreeSet<&'static str>,
    ordered: &mut Vec<&'static Component>,
) -> Result<()> {
    let item = CATALOG
        .iter()
        .chain(SUPPORT)
        .find(|c| c.name == name)
        .with_context(|| {
            format!("unknown component {name}. Run shadcn-leptos list for available components")
        })?;
    if installed.insert(item.name) {
        for required in item.requires {
            resolve(required, installed, ordered)?;
        }
        ordered.push(item);
    }
    Ok(())
}

pub fn add(edits: &mut Edits<'_>, preset: &Preset, components: &[String]) -> Result<()> {
    let mut ordered = Vec::new();
    let mut installed = BTreeSet::new();
    for name in components {
        anyhow::ensure!(
            !SUPPORT.iter().any(|module| name == module.name),
            "{name} is installed as a component dependency"
        );
        resolve(name, &mut installed, &mut ordered)?;
    }
    let mut styles: Styles = serde_json::from_str(include_str!("../registry/styles.json"))?;
    // Keep the catalog installable where Intent UI has no matching component or slot.
    if preset.fields["style"] == INTENT_UI {
        let mut classes = styles.remove("nova").context("missing Nova style")?;
        classes.extend(serde_json::from_str::<BTreeMap<String, String>>(
            include_str!("../registry/intent-ui.json"),
        )?);
        styles.insert(INTENT_UI.into(), classes);
    }
    let choices = styles
        .get(&preset.fields["style"])
        .context("unknown style")?;
    let src = edits.project.src.clone();
    let parent_mod = edits.module_file(&src, "components")?;
    let components_dir = src.join("components");
    let ui_mod = edits.module_file(&components_dir, "ui")?;
    let ui = components_dir.join("ui");
    edits.module(&edits.project.entry.clone(), "components")?;
    edits.module(&parent_mod, "ui")?;
    edits.create(
        &ui.join("LICENSE-shadcn"),
        include_str!("../registry/LICENSE-shadcn").into(),
    )?;
    edits.create(
        &ui.join("LICENSE-shadcn-leptos"),
        include_str!("../LICENSE").into(),
    )?;
    if preset.fields["style"] == INTENT_UI {
        edits.create(
            &ui.join("LICENSE-intent-ui"),
            include_str!("../registry/licenses/intent-ui.txt").into(),
        )?;
    }
    let manifest_path = Path::new("Cargo.toml");
    let mut manifest: DocumentMut = edits
        .read(manifest_path)?
        .context("missing Cargo.toml")?
        .parse()?;
    let deps = manifest
        .entry("dependencies")
        .or_insert(Item::Table(Table::new()));
    dependency(deps, "tailwind-variants", "0.1.0", &[])?;
    let mut roles = BTreeSet::new();
    for item in ordered {
        let module = item.name.replace('-', "_");
        let file = ui.join(format!("{module}.rs"));
        if edits.read(&file)?.is_some() {
            println!("  keeping {}", file.display());
        } else {
            edits.create(&file, render(item, preset, choices)?)?;
        }
        edits.module(&ui_mod, &module)?;
        for dep in item.crates {
            dependency(deps, dep.name, dep.version, dep.features)?;
        }
        roles.extend(item.icons.iter().copied());
    }
    if !roles.is_empty() {
        dependency(deps, "iconify", "=0.3.1", &["offline"])?;
        edits.module(&ui_mod, "icons")?;
        install_icons(edits, &ui, preset, &roles)?;
    }
    edits.put(manifest_path, manifest.to_string());
    Ok(())
}

fn dependency(deps: &mut Item, name: &str, version: &str, features: &[&str]) -> Result<()> {
    let table = deps
        .as_table_like_mut()
        .context("invalid Cargo dependency table")?;
    if !table.contains_key(name) {
        table.insert(name, value(version));
    }
    if features.is_empty() {
        return Ok(());
    }
    let entry = table.get_mut(name).unwrap();
    if let Some(existing) = entry.as_str() {
        let mut t = InlineTable::new();
        t.insert("version", existing.into());
        *entry = value(t);
    }
    let t = entry
        .as_table_like_mut()
        .with_context(|| format!("invalid dependency {name}"))?;
    if !t.contains_key("features") {
        t.insert("features", value(Array::new()));
    }
    let list = t
        .get_mut("features")
        .and_then(Item::as_array_mut)
        .context("invalid Cargo features")?;
    for f in features {
        if !list.iter().any(|v| v.as_str() == Some(f)) {
            list.push(*f);
        }
    }
    Ok(())
}

fn install_icons(
    edits: &mut Edits<'_>,
    ui: &Path,
    preset: &Preset,
    roles: &BTreeSet<&str>,
) -> Result<()> {
    let family = preset.fields["iconLibrary"].as_str();
    let icons: BTreeMap<String, BTreeMap<String, Icon>> =
        serde_json::from_str(include_str!("../registry/icons.json"))?;
    let license = match family {
        "lucide" => include_str!("../registry/licenses/lucide.txt"),
        "tabler" => include_str!("../registry/licenses/tabler.txt"),
        "hugeicons" => include_str!("../registry/licenses/hugeicons.txt"),
        "phosphor" => include_str!("../registry/licenses/phosphor.txt"),
        "remixicon" => include_str!("../registry/licenses/remixicon.txt"),
        _ => anyhow::bail!("unknown icon family {family}"),
    };
    edits.create(
        &Path::new("icons").join(format!("LICENSE-{family}")),
        license.into(),
    )?;
    let file = ui.join("icons.rs");
    let mut content = edits
        .read(&file)?
        .unwrap_or_else(|| include_str!("../registry/templates/icons.rs").into());
    // Earlier installs parsed a complete SVG as an SVG fragment, wrapping
    // client-mounted icons in a <g>. Upgrade only the original helper.
    const HELPER: &str = include_str!("../registry/templates/icons.rs");
    let (original, slotted) = HELPER.split_once("\npub(super) fn icon_with_slot").unwrap();
    let previous = original.replace("tachys::html::InertElement", "tachys::svg::InertElement");
    if let Some(roles) = content.strip_prefix(&previous) {
        content = format!("{original}{roles}");
    }
    let parsed = syn::parse_file(&content).context("parse icons.rs")?;
    if !parsed
        .items
        .iter()
        .any(|i| matches!(i, syn::Item::Fn(f) if f.sig.ident == "icon_with_slot"))
    {
        content.push_str(&format!("\npub(super) fn icon_with_slot{slotted}"));
    }
    let family_icons = icons.get(family).context("unknown icon family")?;
    for &role in roles {
        if preset.fields["style"] == INTENT_UI {
            let svg = match role {
                "CHECKBOX_CHECK" | "SELECT_ITEM_CHECK" => {
                    Some(include_str!("../registry/artwork/intent-check.svg"))
                }
                "SELECT_TRIGGER" => Some(include_str!("../registry/artwork/intent-chevron.svg")),
                "SPINNER" => Some(include_str!("../registry/artwork/intent-ring.svg")),
                _ => None,
            };
            if let Some(svg) = svg {
                if role != "SPINNER" {
                    edits.create(
                        &Path::new("icons").join("LICENSE-heroicons"),
                        include_str!("../registry/licenses/heroicons.txt").into(),
                    )?;
                }
                if !parsed
                    .items
                    .iter()
                    .any(|i| matches!(i, syn::Item::Const(c) if c.ident == role))
                {
                    content.push_str(&format!(
                        "\npub(super) const {role}: &str = {:?};\n",
                        svg.trim()
                    ));
                }
                continue;
            }
        }
        let icon = family_icons
            .get(role)
            .with_context(|| format!("missing {family} icon {role}"))?;
        let existing = parsed
            .items
            .iter()
            .any(|i| matches!(i,syn::Item::Const(c) if c.ident == role));
        if !existing {
            content.push_str(&format!(
                "\npub(super) const {role}: &str = svg!(\"{}\");\n",
                icon.id
            ));
        }
        edits.create(&Path::new("icons").join(&icon.file), icon.svg.clone())?;
    }
    edits.put(&file, content);
    Ok(())
}
