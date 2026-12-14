use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use url::Url;

type Fields = BTreeMap<String, String>;
type Options = BTreeMap<String, Vec<String>>;

pub const INTENT_UI: &str = "intent-ui";

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub base: String,
    pub rtl: bool,
    pub pointer: bool,
    #[serde(flatten)]
    pub fields: Fields,
}

const LAYOUT: &[(&str, u32)] = &[
    ("menuColor", 3),
    ("menuAccent", 3),
    ("radius", 4),
    ("font", 6),
    ("iconLibrary", 6),
    ("theme", 6),
    ("baseColor", 6),
    ("style", 6),
    ("chartColor", 6),
    ("fontHeading", 5),
];

impl Preset {
    pub fn parse(input: &str) -> Result<Self> {
        if input == INTENT_UI {
            let mut preset = Self::parse("b0")?;
            preset.fields.insert("style".into(), INTENT_UI.into());
            return Ok(preset);
        }
        let mut options: Options = serde_json::from_str(include_str!("../registry/options.json"))?;
        options.insert("chartColor".into(), options["theme"].clone());
        options.insert(
            "fontHeading".into(),
            std::iter::once("inherit".into())
                .chain(options["font"].clone())
                .collect(),
        );
        let mut query = Fields::new();
        let code = if input.starts_with("https://") {
            let url = Url::parse(input)?;
            ensure!(
                url.host_str() == Some("ui.shadcn.com")
                    && matches!(url.path().trim_end_matches('/'), "/create" | "/init"),
                "expected a shadcn/create URL"
            );
            query.extend(
                url.query_pairs()
                    .map(|(k, v)| (k.into_owned(), v.into_owned())),
            );
            query.remove("preset")
        } else {
            Some(input.to_owned())
        };
        let mut fields: Fields = options
            .iter()
            .map(|(k, v)| (k.clone(), v[0].clone()))
            .collect();
        let mut legacy = false;
        if let Some(code) = &code {
            ensure!(
                (2..=10).contains(&code.len())
                    && code.is_ascii()
                    && matches!(code.as_bytes()[0], b'a' | b'b'),
                "invalid Create preset code: {code}"
            );
            legacy = code.starts_with('a');
            let mut bits = 0_u64;
            for byte in code[1..].bytes() {
                let digit = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
                    .iter()
                    .position(|&c| c == byte)
                    .context("invalid base62 preset")?;
                bits = bits * 62 + digit as u64;
            }
            for &(field, width) in LAYOUT.iter().take(if legacy { 8 } else { 10 }) {
                let choices = &options[field];
                let index = (bits & ((1 << width) - 1)) as usize;
                fields.insert(
                    field.into(),
                    choices.get(index).unwrap_or(&choices[0]).clone(),
                );
                bits >>= width;
            }
        }
        if legacy {
            let chart = match fields["theme"].as_str() {
                "neutral" => "blue",
                "stone" => "lime",
                "zinc" => "amber",
                "mauve" => "emerald",
                "olive" => "violet",
                "mist" => "rose",
                "taupe" => "cyan",
                other => other,
            }
            .to_owned();
            fields.insert("chartColor".into(), chart);
        }
        if code.is_none() && !query.contains_key("chartColor") {
            fields.insert(
                "chartColor".into(),
                query.get("theme").unwrap_or(&fields["theme"]).clone(),
            );
        }
        for (key, choices) in &options {
            if code.is_some() && !matches!(key.as_str(), "chartColor" | "fontHeading") {
                continue;
            }
            if let Some(val) = query.get(key) {
                ensure!(choices.contains(val), "unknown {key}: {val}");
                fields.insert(key.clone(), val.clone());
            }
        }
        let flag = |name: &str| -> Result<bool> {
            query.get(name).map_or(Ok(false), |v| {
                v.parse().with_context(|| format!("invalid {name}"))
            })
        };
        let preset = Self {
            fields,
            base: query.get("base").cloned().unwrap_or_else(|| "aria".into()),
            rtl: flag("rtl")?,
            pointer: flag("pointer")?,
        };
        preset.validate()?;
        Ok(preset)
    }

    pub fn validate(&self) -> Result<()> {
        let options: Options = serde_json::from_str(include_str!("../registry/options.json"))?;
        for &(field, _) in LAYOUT {
            let val = self
                .fields
                .get(field)
                .with_context(|| format!("preset is missing {field}"))?;
            let key = match field {
                "style" if val == INTENT_UI => continue,
                "chartColor" => "theme",
                "fontHeading" if val == "inherit" => continue,
                "fontHeading" => "font",
                _ => field,
            };
            ensure!(options[key].contains(val), "unknown {field}: {val}");
        }
        ensure!(
            matches!(self.base.as_str(), "aria" | "radix" | "base"),
            "unknown primitive base: {}",
            self.base
        );
        for field in ["baseColor", "theme", "chartColor"] {
            let v = &self.fields[field];
            if v == "gray" {
                bail!(
                    "gray is reserved in the preset format but has no theme in the upstream registry"
                );
            }
            if field != "baseColor" && options["baseColor"].contains(v) {
                ensure!(
                    *v == self.fields["baseColor"],
                    "{field} {v} is unavailable for base color {}",
                    self.fields["baseColor"]
                );
            }
        }
        Ok(())
    }

    pub fn css(&self, source_path: &str) -> Result<(String, String)> {
        let f = &self.fields;
        if f["style"] == INTENT_UI {
            return Ok((String::new(), format!("\n@source \"{source_path}\";\n")));
        }
        let colors: BTreeMap<String, BTreeMap<String, Fields>> =
            serde_json::from_str(include_str!("../registry/themes.json"))?;
        let fonts: BTreeMap<String, Fields> =
            serde_json::from_str(include_str!("../registry/fonts.json"))?;
        let body = &fonts[&f["font"]];
        let heading = if f["fontHeading"] == "inherit" {
            body
        } else {
            &fonts[&f["fontHeading"]]
        };
        let mut imports = String::new();
        for font in [body, heading] {
            let url = format!(
                "@import url(\"https://cdn.jsdelivr.net/npm/{}@5/index.css\");\n",
                font["dependency"]
            );
            if !imports.contains(&url) {
                imports.push_str(&url);
            }
        }
        let mut css = format!(
            "\n@source \"{source_path}\";\n@custom-variant dark (&:is(.dark *));\n\n@theme inline {{\n"
        );
        css.push_str(&format!(
            "  --font-{}: {};\n  --font-heading: {};\n",
            body["kind"], body["family"], heading["family"]
        ));
        for k in colors[&f["baseColor"]]["light"]
            .keys()
            .filter(|k| *k != "radius")
        {
            css.push_str(&format!("  --color-{k}: var(--{k});\n"));
        }
        for (size, scale) in [
            ("sm", "0.6"),
            ("md", "0.8"),
            ("lg", "1.0"),
            ("xl", "1.4"),
            ("2xl", "1.8"),
            ("3xl", "2.2"),
            ("4xl", "2.6"),
        ] {
            css.push_str(&format!(
                "  --radius-{size}: calc(var(--radius) * {scale});\n"
            ));
        }
        css.push_str("}\n");
        for (mode, selector) in [("light", ":root"), ("dark", ".dark")] {
            let mut vars = colors[&f["baseColor"]][mode].clone();
            vars.extend(colors[&f["theme"]][mode].clone());
            vars.extend(
                colors[&f["chartColor"]][mode]
                    .iter()
                    .filter(|(k, _)| k.starts_with("chart-"))
                    .map(|(k, v)| (k.clone(), v.clone())),
            );
            if f["menuAccent"] == "bold" {
                vars.insert("accent".into(), vars["primary"].clone());
                vars.insert(
                    "accent-foreground".into(),
                    vars["primary-foreground"].clone(),
                );
            }
            if mode == "light" && f["radius"] != "default" {
                let radius = match &*f["radius"] {
                    "none" => "0",
                    "small" => "0.45rem",
                    "medium" => "0.625rem",
                    "large" => "0.875rem",
                    _ => bail!("invalid radius"),
                };
                vars.insert("radius".into(), radius.into());
            }
            css.push_str(&format!("\n{selector} {{\n"));
            for (k, v) in vars {
                css.push_str(&format!("  --{k}: {v};\n"));
            }
            css.push_str("}\n");
        }
        css.push_str(&format!("\n@layer base {{\n  * {{ @apply border-border outline-ring/50; }}\n  body {{ @apply bg-background text-foreground; font-family: {}; }}\n",body["family"]));
        if self.pointer {
            css.push_str(
                "  button:not(:disabled), [role=button]:not(:disabled) { cursor: pointer; }\n",
            );
        }
        css.push_str("}\n");
        Ok((imports, css))
    }
}
