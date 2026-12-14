use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, IsTerminal, Write},
    path::{Component, Path, PathBuf},
    process::Command,
};
use toml_edit::DocumentMut;

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}
#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
    dependencies: Vec<Dependency>,
}
#[derive(Deserialize)]
struct Target {
    kind: Vec<String>,
    src_path: PathBuf,
}
#[derive(Deserialize)]
struct Dependency {
    name: String,
}

pub struct Project {
    pub root: PathBuf,
    pub entry: PathBuf,
    pub src: PathBuf,
}

impl Project {
    pub fn find(dir: &Path, name: Option<&str>) -> Result<Self> {
        let output = Command::new("cargo")
            .args([
                "metadata",
                "--no-deps",
                "--offline",
                "--format-version",
                "1",
            ])
            .current_dir(dir)
            .output()
            .context("run cargo metadata")?;
        ensure!(
            output.status.success(),
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        let dir = dir.canonicalize()?;
        let metadata: Metadata = serde_json::from_slice(&output.stdout)?;
        let mut apps: Vec<_> = metadata
            .packages
            .iter()
            .filter(|p| p.dependencies.iter().any(|d| d.name == "leptos"))
            .collect();
        ensure!(
            !apps.is_empty(),
            "no Leptos package found in this Cargo workspace"
        );
        apps.sort_by_key(|p| &p.name);
        let app = if let Some(name) = name {
            apps.iter()
                .copied()
                .find(|p| p.name == name)
                .context("no such Leptos package")?
        } else if let Some(local) = apps
            .iter()
            .filter(|p| dir.starts_with(p.manifest_path.parent().unwrap()))
            .max_by_key(|p| p.manifest_path.components().count())
        {
            *local
        } else if apps.len() == 1 {
            apps[0]
        } else {
            let names: Vec<_> = apps.iter().map(|p| p.name.as_str()).collect();
            ensure!(
                io::stdin().is_terminal(),
                "choose a package with --package ({})",
                names.join(", ")
            );
            eprint!("Leptos package ({}): ", names.join(", "));
            io::stderr().flush()?;
            let mut answer = String::new();
            io::stdin().read_line(&mut answer)?;
            apps.iter()
                .copied()
                .find(|p| p.name == answer.trim())
                .context("unknown package")?
        };
        let root = app.manifest_path.parent().unwrap().canonicalize()?;
        let entry = app
            .targets
            .iter()
            .find(|t| {
                t.kind
                    .iter()
                    .any(|k| matches!(k.as_str(), "lib" | "rlib" | "cdylib"))
            })
            .or_else(|| {
                app.targets
                    .iter()
                    .find(|t| t.kind.iter().any(|k| k == "bin"))
            })
            .context("missing library or binary target")?
            .src_path
            .strip_prefix(&root)?
            .to_owned();
        Ok(Self {
            src: entry.parent().unwrap().into(),
            entry,
            root,
        })
    }

    pub fn safe(&self, relative: &Path) -> Result<PathBuf> {
        ensure!(
            !relative.as_os_str().is_empty()
                && relative
                    .components()
                    .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
            "expected a package-relative path: {}",
            relative.display()
        );
        let path = self.root.join(relative);
        for ancestor in path.ancestors() {
            if fs::symlink_metadata(ancestor).is_ok() {
                ensure!(
                    ancestor.canonicalize()?.starts_with(&self.root),
                    "path leaves the package: {}",
                    relative.display()
                );
                break;
            }
        }
        Ok(path)
    }

    pub fn stylesheet(&self, explicit: Option<&Path>) -> Result<PathBuf> {
        if let Some(path) = explicit {
            self.safe(path)?;
            return Ok(path.into());
        }
        let manifest: DocumentMut = fs::read_to_string(self.root.join("Cargo.toml"))?.parse()?;
        if let Some(path) = manifest
            .get("package")
            .and_then(|v| v.get("metadata"))
            .and_then(|v| v.get("leptos"))
            .and_then(|v| v.get("tailwind-input-file"))
            .and_then(|v| v.as_str())
        {
            self.safe(Path::new(path))?;
            return Ok(path.into());
        }
        let mut candidates = Vec::new();
        find_css(&self.root, &mut candidates)?;
        match candidates.as_slice() {
            [] => Ok("style/tailwind.css".into()),
            [file] => Ok(file.strip_prefix(&self.root)?.into()),
            _ => bail!("multiple Tailwind entry stylesheets found; choose one with --css"),
        }
    }
}

pub fn uses_tailwind(source: &str) -> bool {
    source.lines().any(|line| {
        line.trim_start()
            .strip_prefix("@import")
            .is_some_and(|rest| {
                let path = rest.trim_start();
                path.starts_with("\"tailwindcss\"") || path.starts_with("'tailwindcss'")
            })
    })
}
fn find_css(dir: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let ty = entry.file_type()?;
        if ty.is_dir() {
            let name = entry.file_name();
            if !name.to_string_lossy().starts_with('.')
                && !matches!(
                    name.to_str(),
                    Some("target" | "node_modules" | "dist" | "build" | "vendor" | "pkg")
                )
                && !path.join("Cargo.toml").exists()
            {
                find_css(&path, found)?;
            }
        } else if ty.is_file()
            && path.extension().is_some_and(|e| e == "css")
            && uses_tailwind(&fs::read_to_string(&path)?)
        {
            found.push(path);
        }
    }
    Ok(())
}

/// Read and validate all edits before atomically replacing individual files.
/// Every operation is repeatable after an interrupted installation.
pub struct Edits<'a> {
    pub project: &'a Project,
    files: BTreeMap<PathBuf, String>,
}
impl<'a> Edits<'a> {
    pub fn new(project: &'a Project) -> Self {
        Self {
            project,
            files: BTreeMap::new(),
        }
    }
    pub fn read(&self, p: &Path) -> Result<Option<String>> {
        if let Some(s) = self.files.get(p) {
            return Ok(Some(s.clone()));
        }
        match fs::read_to_string(self.project.safe(p)?) {
            Ok(s) => Ok(Some(s)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("read {}", p.display())),
        }
    }
    pub fn put(&mut self, p: &Path, s: String) {
        self.files.insert(p.into(), s);
    }
    pub fn create(&mut self, p: &Path, s: String) -> Result<()> {
        if self.read(p)?.is_none() {
            self.put(p, s);
        }
        Ok(())
    }
    /// The Create styles use the shared state variants, scroll utilities and
    /// animations even in apps that build Tailwind without a package manager.
    pub fn style_utilities(&mut self, entry: &Path, intent_ui: bool) -> Result<()> {
        let mut css = self.read(entry)?.context("missing configured stylesheet")?;
        let dir = entry
            .parent()
            .unwrap_or(Path::new(""))
            .join("shadcn-leptos");
        self.create(
            &dir.join("LICENSE-shadcn-leptos"),
            include_str!("../LICENSE").into(),
        )?;
        let mut imports = String::new();
        for (package, file, source, license, license_text) in [
            (
                "tw-animate-css",
                "animations.css",
                include_str!("../registry/css/animations.css"),
                "LICENSE-tw-animate-css",
                include_str!("../registry/licenses/tw-animate-css.txt"),
            ),
            (
                "shadcn/tailwind.css",
                "utilities.css",
                include_str!("../registry/css/utilities.css"),
                "LICENSE-shadcn",
                include_str!("../registry/LICENSE-shadcn"),
            ),
        ]
        .into_iter()
        .chain(intent_ui.then_some((
            "",
            "intent-ui.css",
            include_str!("../registry/css/intent-ui.css"),
            "LICENSE-intent-ui",
            include_str!("../registry/licenses/intent-ui.txt"),
        ))) {
            let relative = format!("./shadcn-leptos/{file}");
            let imports_path = |path: &str| {
                css.lines()
                    .filter_map(|line| line.trim_start().strip_prefix("@import"))
                    .map(str::trim_start)
                    .any(|rest| {
                        rest.starts_with(&format!("\"{path}\""))
                            || rest.starts_with(&format!("'{path}'"))
                    })
            };
            if !package.is_empty() && imports_path(package) {
                continue;
            }
            self.create(&dir.join(file), source.into())?;
            self.create(&dir.join(license), license_text.into())?;
            if !imports_path(&relative) {
                imports.push_str(&format!("@import \"{relative}\";\n"));
            }
        }
        if !imports.is_empty() {
            let at = css
                .match_indices("@import")
                .find_map(|(start, _)| {
                    let rest = &css[start..];
                    uses_tailwind(rest.lines().next()?)
                        .then(|| rest.find(';').map(|end| start + end + 1))
                        .flatten()
                })
                .unwrap_or(0);
            css.insert_str(at, &format!("\n{imports}"));
            self.put(entry, css);
        }
        Ok(())
    }
    pub fn module(&mut self, p: &Path, name: &str) -> Result<()> {
        let mut s = self.read(p)?.unwrap_or_default();
        let parsed = syn::parse_file(&s).with_context(|| format!("parse {}", p.display()))?;
        if let Some(m) = parsed.items.iter().find_map(|i| match i {
            syn::Item::Mod(m) if m.ident == name => Some(m),
            _ => None,
        }) {
            ensure!(
                m.content.is_none() && !m.attrs.iter().any(|a| a.path().is_ident("path")),
                "{} defines a custom module {name}; choose an external module file",
                p.display()
            );
            return Ok(());
        }
        s.push_str(&format!("\npub mod {name};\n"));
        self.put(p, s);
        Ok(())
    }
    pub fn module_file(&self, dir: &Path, name: &str) -> Result<PathBuf> {
        let flat = dir.join(format!("{name}.rs"));
        let nested = dir.join(name).join("mod.rs");
        if self.read(&flat)?.is_some() {
            ensure!(self.read(&nested)?.is_none(), "ambiguous module {name}");
            Ok(flat)
        } else {
            Ok(nested)
        }
    }
    pub fn apply(self) -> Result<()> {
        let mut staged = Vec::new();
        for (p, contents) in self.files {
            let path = self.project.safe(&p)?;
            if fs::read_to_string(&path).ok().as_ref() == Some(&contents) {
                continue;
            }
            let parent = path.parent().unwrap();
            fs::create_dir_all(parent)?;
            let mut file = tempfile::NamedTempFile::new_in(parent)?;
            if let Ok(meta) = fs::metadata(&path) {
                file.as_file().set_permissions(meta.permissions())?;
            }
            file.write_all(contents.as_bytes())?;
            file.flush()?;
            staged.push((p, path, file));
        }
        // The configuration is the completion marker for init.
        staged.sort_by_key(|(p, _, _)| p == Path::new("components.json"));
        for (p, path, file) in staged {
            file.persist(path)?;
            println!("  {}", p.display());
        }
        Ok(())
    }
}
