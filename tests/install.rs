use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::TempDir;

fn package(root: &Path, name: &str) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "// application code\n").unwrap();
    fs::write(root.join("Cargo.toml"),format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nleptos='0.8'\n")).unwrap();
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_shadcn-leptos"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}
fn ok(dir: &Path, args: &[&str]) {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
fn text(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn adding_later_preserves_source_and_icon_customizations() {
    let temp = TempDir::new().unwrap();
    let p = temp.path();
    package(p, "app");
    fs::create_dir(p.join("assets")).unwrap();
    fs::write(
        p.join("assets/app.css"),
        "@import 'tailwindcss';\nbody { margin: 0; }\n",
    )
    .unwrap();
    ok(p, &["init", "--preset", "b1a0RuodW"]);
    assert!(!p.join("src/components").exists());
    assert_eq!(
        text(p, "assets/shadcn-leptos/LICENSE-shadcn-leptos"),
        include_str!("../LICENSE")
    );
    let css = text(p, "assets/app.css");
    assert!(css.contains("body { margin: 0; }") && css.contains("@source \"../src\";"));
    let config: Value = serde_json::from_str(&text(p, "components.json")).unwrap();
    assert_eq!(config["preset"]["style"], "mira");
    assert_eq!(config["preset"]["iconLibrary"], "tabler");
    ok(p, &["init", "--preset", "b1a0RuodW"]);
    assert_eq!(text(p, "assets/app.css"), css);
    ok(p, &["add", "button"]);
    assert!(!p.join("icons").exists());
    assert!(!p.join("src/components/ui/icons.rs").exists());
    assert!(!text(p, "Cargo.toml").contains("iconify"));
    assert_eq!(
        text(p, "src/components/ui/LICENSE-shadcn-leptos"),
        include_str!("../LICENSE")
    );
    let button = "src/components/ui/button.rs";
    let own = text(p, button) + "\n// my button\n";
    fs::write(p.join(button), &own).unwrap();
    ok(p, &["add", "select", "button"]);
    let icons = "src/components/ui/icons.rs";
    let custom = text(p, icons).replace("tabler:selector", "tabler:check");
    fs::write(p.join(icons), &custom).unwrap();
    let mod_rs = text(p, "src/components/ui/mod.rs");
    ok(p, &["add", "select", "button"]);
    assert_eq!(text(p, button), own);
    assert_eq!(text(p, icons), custom);
    assert_eq!(text(p, "src/components/ui/mod.rs"), mod_rs);
    assert_eq!(fs::read_dir(p.join("icons/tabler")).unwrap().count(), 5);
}

#[test]
fn workspace_choice_and_failures_leave_the_app_intact() {
    let temp = TempDir::new().unwrap();
    let p = temp.path();
    fs::write(
        p.join("Cargo.toml"),
        "[workspace]\nmembers=['first','second']\nresolver='3'\n",
    )
    .unwrap();
    for name in ["first", "second"] {
        package(&p.join(name), name);
    }
    assert!(!run(p, &["init", "--preset", "b0"]).status.success());
    assert!(
        !run(p, &["-p", "second", "init", "--preset", "no-such-preset"])
            .status
            .success()
    );
    assert!(!p.join("second/components.json").exists());
    ok(p, &["-p", "second", "init", "--preset", "a0"]);
    let config: Value = serde_json::from_str(&text(p, "second/components.json")).unwrap();
    assert_eq!(config["preset"]["chartColor"], "blue");
    assert!(!p.join("first/components.json").exists());
    assert!(
        !run(p, &["-p", "second", "add", "select", "unknown"])
            .status
            .success()
    );
    assert!(!p.join("second/src/components").exists());
}

#[test]
fn all_create_styles_and_icon_families_resolve() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let families = ["lucide", "hugeicons", "tabler", "phosphor", "remixicon"];
    for (i, style) in [
        "nova", "vega", "maia", "lyra", "mira", "luma", "sera", "rhea",
    ]
    .iter()
    .enumerate()
    {
        let p: PathBuf = root.join(style);
        package(&p, "app");
        let url = format!(
            "https://ui.shadcn.com/create?style={style}&iconLibrary={}",
            families[i % 5]
        );
        ok(&p, &["init", "--preset", &url]);
        assert!(!text(&p, "style/tailwind.css").contains("intent-ui.css"));
        let available = run(&p, &["list"]);
        assert!(available.status.success());
        let names = String::from_utf8(available.stdout).unwrap();
        assert_eq!(names.lines().count(), 67);
        ok(&p, &["add", "--all"]);
        for component in names.lines() {
            let module = component.replace('-', "_");
            let source = text(&p, &format!("src/components/ui/{module}.rs"));
            assert_eq!(source.matches("tv! {").count(), 1);
            assert!(!source.contains("{{"));
            syn::parse_file(&source).unwrap();
        }
        let icons = text(&p, "src/components/ui/icons.rs");
        assert_eq!(icons.matches("const SELECT_").count(), 2);
    }
}

#[test]
fn intent_ui_installs_its_theme_and_the_full_catalog() {
    let temp = TempDir::new().unwrap();
    let p = temp.path();
    package(p, "app");
    ok(p, &["init", "--preset", "intent-ui"]);
    let config: Value = serde_json::from_str(&text(p, "components.json")).unwrap();
    assert_eq!(config["preset"]["style"], "intent-ui");
    let entry = text(p, "style/tailwind.css");
    let import = "@import \"./shadcn-leptos/intent-ui.css\";";
    assert!(entry.contains(import) && entry.contains("@source \"../src\";"));
    assert!(!entry.contains("--radius"));
    let theme = "style/shadcn-leptos/intent-ui.css";
    let css = text(p, theme) + "\n/* app theme edit */\n";
    fs::write(p.join(theme), &css).unwrap();
    ok(p, &["init", "--preset", "intent-ui"]);
    ok(p, &["add", "--all"]);
    assert_eq!(text(p, theme), css);
    assert_eq!(text(p, "style/tailwind.css"), entry);
    assert!(text(p, "src/components/ui/button.rs").contains("[--btn-bg:var(--color-primary)]"));
    assert!(p.join("src/components/ui/data_table.rs").is_file());
    for path in [
        "style/shadcn-leptos/LICENSE-intent-ui",
        "src/components/ui/LICENSE-intent-ui",
    ] {
        assert_eq!(
            text(p, path),
            include_str!("../registry/licenses/intent-ui.txt")
        );
    }
    assert!(!run(p, &["init", "--preset", "b0"]).status.success());
}

#[test]
fn shared_dependencies_and_later_icon_roles_are_installed_once() {
    let temp = TempDir::new().unwrap();
    let p = temp.path();
    package(p, "app");
    ok(p, &["init", "--preset", "b0"]);
    ok(p, &["add", "sheet", "alert-dialog"]);
    let modules = text(p, "src/components/ui/mod.rs");
    for name in ["sheet", "alert_dialog", "dialog", "button"] {
        assert_eq!(modules.matches(&format!("pub mod {name};")).count(), 1);
    }
    let path = "src/components/ui/icons.rs";
    let existing = text(p, path);
    assert!(!existing.contains("CHECKBOX_CHECK"));
    let custom = existing.replace("lucide:x", "lucide:circle-x");
    fs::write(p.join(path), &custom).unwrap();
    ok(p, &["add", "checkbox", "select", "checkbox"]);
    let icons = text(p, path);
    assert!(icons.starts_with(&custom));
    assert_eq!(icons.matches("const CHECKBOX_CHECK").count(), 1);
    assert!(!icons.contains("CAROUSEL_NEXT"));
    let files = fs::read_dir(p.join("icons/lucide")).unwrap().count();
    assert_eq!(files, 5);
}

#[test]
fn existing_css_imports_and_edits_survive_catalog_upgrades() {
    let temp = TempDir::new().unwrap();
    let p = temp.path();
    package(p, "app");
    fs::create_dir(p.join("style")).unwrap();
    let css = "style/tailwind.css";
    fs::write(
        p.join(css),
        "@import 'tailwindcss';\n@import 'tw-animate-css';\n",
    )
    .unwrap();
    ok(p, &["init", "--preset", "b0"]);
    let installed = text(p, css);
    assert!(installed.contains("@import \"./shadcn-leptos/utilities.css\";"));
    assert!(!p.join("style/shadcn-leptos/animations.css").exists());
    let utilities = "style/shadcn-leptos/utilities.css";
    fs::write(p.join(utilities), "/* local utilities */").unwrap();
    fs::write(
        p.join(css),
        installed.replace("@import \"./shadcn-leptos/utilities.css\";\n", ""),
    )
    .unwrap();
    ok(p, &["add", "accordion"]);
    assert_eq!(text(p, utilities), "/* local utilities */");
    let updated = text(p, css);
    assert_eq!(updated.matches("shadcn-leptos/utilities.css").count(), 1);
    ok(p, &["add", "alert"]);
    assert_eq!(text(p, css), updated);
}
