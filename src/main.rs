mod preset;
mod project;
mod registry;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use preset::{INTENT_UI, Preset};
use project::{Edits, Project};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(
    name = "shadcn-leptos",
    version,
    about = "Install editable shadcn/ui components in a Leptos app"
)]
struct Cli {
    /// Workspace or package directory.
    #[arg(long, short = 'C', global = true, default_value = ".")]
    cwd: PathBuf,
    /// Target Leptos package in a Cargo workspace.
    #[arg(long, short = 'p', global = true)]
    package: Option<String>,
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// Apply a style preset and configure Tailwind v4.
    Init {
        /// An encoded Create preset, a https://ui.shadcn.com/create URL, or intent-ui.
        #[arg(long)]
        preset: Option<String>,
        /// Tailwind v4 entry stylesheet, relative to the selected package.
        #[arg(long)]
        css: Option<PathBuf>,
    },
    /// List installable components.
    List,
    /// Install components and their dependencies.
    Add {
        #[arg(required_unless_present="all",num_args=1..,conflicts_with="all")]
        components: Vec<String>,
        /// Install the complete catalog.
        #[arg(long)]
        all: bool,
    },
}
#[derive(Deserialize, Serialize)]
struct Config {
    preset: Preset,
    css: PathBuf,
}
fn main() -> Result<()> {
    let args = Cli::parse();
    if matches!(args.command, Commands::List) {
        for name in registry::names() {
            println!("{name}");
        }
        return Ok(());
    }
    let project = Project::find(&args.cwd, args.package.as_deref())?;
    let lock_dir = project.safe(Path::new("target"))?;
    fs::create_dir_all(&lock_dir)?;
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_dir.join(".shadcn-leptos.lock"))?;
    lock.lock()?;
    let mut edits = Edits::new(&project);
    let config_path = Path::new("components.json");
    match args.command {
        Commands::Init { preset, css } => {
            if let Some(existing) = edits.read(config_path)? {
                let config: Config = serde_json::from_str(&existing)
                    .context("an existing components.json belongs to another setup")?;
                ensure!(
                    preset
                        .as_deref()
                        .map(Preset::parse)
                        .transpose()?
                        .as_ref()
                        .is_none_or(|p| *p == config.preset)
                        && css.as_ref().is_none_or(|p| *p == config.css),
                    "already initialized; existing configuration and stylesheet were preserved"
                );
                config.preset.validate()?;
                edits.style_utilities(&config.css, config.preset.fields["style"] == INTENT_UI)?;
                edits.apply()?;
                println!("Already initialized.");
                return Ok(());
            }
            let preset = match preset {
                Some(input) => Preset::parse(&input)?,
                None if io::stdin().is_terminal() => {
                    eprint!("Create preset, URL, or intent-ui [b0, Nova/Lucide]: ");
                    io::stderr().flush()?;
                    let mut input = String::new();
                    io::stdin().read_line(&mut input)?;
                    Preset::parse(if input.trim().is_empty() {
                        "b0"
                    } else {
                        input.trim()
                    })?
                }
                None => Preset::parse("b0")?,
            };
            let css = project.stylesheet(css.as_deref())?;
            ensure!(
                css.extension().is_some_and(|ext| ext == "css"),
                "expected a .css Tailwind v4 entry stylesheet"
            );
            let current = edits.read(&css)?.unwrap_or_default();
            ensure!(
                !current.contains("@tailwind base") && !current.contains("@tailwind utilities"),
                "this installer requires Tailwind CSS v4"
            );
            let relative = pathdiff::diff_paths(
                project.root.join(&project.src),
                project.safe(&css)?.parent().unwrap(),
            )
            .context("resolve Rust @source path")?;
            let source_path = relative.to_string_lossy().replace('\\', "/");
            ensure!(
                !source_path.contains(['\"', '\n', '\r']),
                "unsupported characters in Rust source path"
            );
            let (fonts, theme) = preset.css(if source_path.is_empty() {
                "."
            } else {
                &source_path
            })?;
            let tailwind = if project::uses_tailwind(&current) {
                ""
            } else {
                "@import \"tailwindcss\";\n"
            };
            const MARKER: &str = "/* shadcn-leptos theme */";
            let theme = format!("{MARKER}\n{theme}");
            if current.contains(MARKER) {
                ensure!(
                    current.ends_with(&theme) && current.starts_with(&fonts),
                    "this stylesheet already contains a different shadcn-leptos theme"
                );
            } else {
                edits.put(&css, format!("{fonts}{tailwind}{current}\n{theme}"));
            }
            let manifest_path = Path::new("Cargo.toml");
            let mut manifest: toml_edit::DocumentMut = edits
                .read(manifest_path)?
                .context("missing Cargo.toml")?
                .parse()?;
            if let Some(leptos) = manifest
                .get_mut("package")
                .and_then(|p| p.get_mut("metadata"))
                .and_then(|m| m.get_mut("leptos"))
            {
                leptos["tailwind-input-file"] = toml_edit::value(css.to_string_lossy().to_string());
                edits.put(manifest_path, manifest.to_string());
            } else if current.is_empty() {
                println!(
                    "Use {} as the Tailwind v4 input in your app's asset build.",
                    css.display()
                );
            }
            println!(
                "Initialized {} / {}. Tailwind entry: {}",
                preset.fields["style"],
                preset.fields["iconLibrary"],
                css.display()
            );
            edits.style_utilities(&css, preset.fields["style"] == INTENT_UI)?;
            edits.put(
                config_path,
                serde_json::to_string_pretty(&Config { preset, css })? + "\n",
            );
        }
        Commands::List => unreachable!(),
        Commands::Add {
            mut components,
            all,
        } => {
            if all {
                components = registry::names().map(str::to_owned).collect();
            }
            let contents = edits
                .read(config_path)?
                .context("run shadcn-leptos init first")?;
            let config: Config = serde_json::from_str(&contents)?;
            config.preset.validate()?;
            edits.style_utilities(&config.css, config.preset.fields["style"] == INTENT_UI)?;
            registry::add(&mut edits, &config.preset, &components)?;
        }
    }
    edits.apply()?;
    Ok(())
}
