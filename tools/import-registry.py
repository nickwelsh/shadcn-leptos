"""Import reviewed upstream sources into the offline component registry.

Input is a directory containing shadcn's preset.ts, themes.ts, font-definitions.ts,
transform-menu.ts, and /r/styles/aria-{style}/{component}.json saved as
{style}-{component}.json. See registry/README.md for the source revision.
"""
import json
from pathlib import Path
import re
import sys
import subprocess
import tempfile


def refresh_collection_styles(upstream, transformer):
    """Refresh only collection parts using the pinned official style transform.

    The transformer is prepare.cjs's bundled reference/transform.cjs. No Cargo
    or browser build is needed. Full registry imports also accept the generated
    {style}-base-select.json alongside their existing Aria source inventory.
    """
    registry = Path(__file__).resolve().parents[1] / "registry"
    parts = {
        "select": {"SelectGroup", "SelectLabel", "SelectSeparator", "SelectInput", "SelectEmpty"},
        "combobox": {"ComboboxGroup", "ComboboxLabel", "ComboboxSeparator"},
        "command": {"CommandDialog", "CommandGroup", "CommandSeparator", "CommandShortcut"},
        "base-select": {"SelectScrollUpButton", "SelectScrollDownButton"},
        "base-scroll-area": {"ScrollArea", "ScrollBar"},
        "base-menubar": {"MenubarCheckboxItem", "MenubarRadioItem"},
        "questionnaire": {"QuestionnaireChoice"},
        "sidebar": {"SidebarMenuSkeleton"},
    }
    styles = json.loads((registry / "styles.json").read_text())
    script = r"""
const fs = require('node:fs'), path = require('node:path');
const {createStyleMap, transformStyle} = require(path.resolve(process.argv[2]));
(async () => {
  const root = path.join(process.argv[1], 'apps/v4/registry'), result = {};
  for (const style of JSON.parse(process.argv[3])) {
    const styleMap = createStyleMap(fs.readFileSync(path.join(root, `styles/style-${style}.css`), 'utf8'));
    result[style] = {};
    for (const family of JSON.parse(process.argv[4])) {
      const base = family.startsWith('base-') ? 'base' : 'aria';
      const name = family.replace(/^base-/, '');
      const source = fs.readFileSync(path.join(root, `bases/${base}/ui/${name}.tsx`), 'utf8');
      result[style][family] = await transformStyle(source, {styleMap});
    }
  }
  process.stdout.write(JSON.stringify(result));
})().catch(error => { console.error(error); process.exitCode = 1; });
"""
    sources = json.loads(subprocess.check_output([
        "node", "-e", script, str(upstream), str(transformer),
        json.dumps(list(styles)), json.dumps(list(parts)),
    ]))
    with tempfile.TemporaryDirectory(prefix="collection-styles-") as temporary:
        directory = Path(temporary)
        for style, families in sources.items():
            for family, content in families.items():
                (directory / f"{style}-{family}.json").write_text(json.dumps({"files": [{"content": content}]}))
            ast = json.loads(subprocess.check_output([
                "node", str(Path(__file__).with_name("read-registry.cjs")), str(directory), style,
            ]))
            for family, functions in parts.items():
                for function in sorted(functions):
                    counts = {}
                    for node in ast[family]["functions"][function]:
                        tag = node["tag"].replace(".", "_")
                        counts[tag] = counts.get(tag, 0) + 1
                        key = f"{'menubar' if family == 'base-menubar' else family}.{function}.{tag}{counts[tag]}"
                        if family == "base-menubar" and tag != "span":
                            continue
                        if family == "questionnaire" and tag != "QuestionnairePrimitive_ChoiceShortcut":
                            continue
                        styles[style][key] = node["classes"]
    (registry / "styles.json").write_text(json.dumps(styles, indent=2, ensure_ascii=False) + "\n")


if len(sys.argv) > 1 and sys.argv[1] == "--collection-styles":
    if len(sys.argv) != 4:
        raise SystemExit("usage: import-registry.py --collection-styles PINNED_UPSTREAM REFERENCE_TRANSFORM_CJS")
    refresh_collection_styles(Path(sys.argv[2]), Path(sys.argv[3]))
    raise SystemExit(0)

source = Path(sys.argv[1])
registry = Path(__file__).resolve().parents[1] / "registry"


def capture(pattern, text):
    match = re.search(pattern, text, re.S)
    if not match:
        raise ValueError(f"upstream structure changed: {pattern}")
    return match[1]


def save(name, data):
    (registry / name).write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")


def primitive_classes(key, classes):
    # The Rust port renders native inputs inside the label and uses ARIA
    # attributes for pressed/selected tabs. Match the DOM that it supplies.
    family = key.split(".", 1)[0]
    classes = classes.replace("cn-font-heading", "font-heading")
    if family in ("switch", "checkbox", "radio-group"):
        checked = "group-has-checked/switch" if key == "switch.Switch.span1" else "has-checked"
        unchecked = "group-not-has-checked/switch" if checked.startswith("group-") else "not-has-checked"
        for flag in ("not-data-selected", "data-unchecked"):
            classes = classes.replace(flag + ":", unchecked + ":")
        for flag in ("data-selected", "data-checked"):
            classes = classes.replace(flag + ":", checked + ":")
        # Radio tracks keyboard modality even when the native pseudo-class
        # stays false on an already-focused input (notably Firefox + Space).
        if family != "radio-group":
            classes = classes.replace("data-focus-visible:", "has-focus-visible:")
        classes = classes.replace("data-disabled:", "has-disabled:").replace("data-[disabled]:", "has-disabled:")
    elif family in ("tabs", "toggle", "toggle-group"):
        state = "aria-selected:" if family == "tabs" else "aria-pressed:"
        for flag in ("data-selected:", "data-active:", "data-[state=on]:", "data-pressed:"):
            classes = classes.replace(flag, state)
    return classes


(registry / "css/utilities.css").write_text((source / "tailwind.css").read_text())

preset = (source / "preset.ts").read_text()
options = {}
for key, group in (("style", "STYLES"), ("baseColor", "BASE_COLORS"),
                   ("theme", "THEMES"), ("iconLibrary", "ICON_LIBRARIES"),
                   ("font", "FONTS"), ("radius", "RADII"),
                   ("menuAccent", "MENU_ACCENTS"), ("menuColor", "MENU_COLORS")):
    options[key] = re.findall(r'"([^"]+)"', capture(rf"const PRESET_{group} = \[(.*?)\]", preset))
save("options.json", options)
themes = capture(r"THEMES: RegistryItem\[\] = (\[.*?\n\])", (source / "themes.ts").read_text())
themes = re.sub(r'(?m)^(\s*)(\w+):', r'\1"\2":', themes)
save("themes.json", {x["name"]: x["cssVars"] for x in json.loads(re.sub(r",(\s*[}\]])", r"\1", themes))})
fonts = (source / "font-definitions.ts").read_text().split("export const FONT_DEFINITIONS")[1]
save("fonts.json", {name: {"family": family, "kind": kind, "dependency": dep}
                    for name, kind, family, dep in re.findall(r'name: "([^"]+)".*?type: "([^"]+)".*?family: "([^"]+)".*?dependency: "([^"]+)"', fonts, re.S)})
(registry / "translucent.txt").write_text(capture(r'TRANSLUCENT_CLASSES =\s*"([^"]+)"', (source / "transform-menu.ts").read_text()) + "\n")

styles = {}
for style in options["style"]:
    def component(name):
        return json.loads((source / f"{style}-{name}.json").read_text())["files"][0]["content"]

    button = component("button")
    classes = {"button.base": capture(r'cva\(\s*"([^"]+)"', button)}
    for axis in ("variant", "size"):
        choices = capture(rf"\b{axis}: \{{(.*?)\n      \}}", button)
        for key, value in re.findall(r'("?[\w-]+"?):\s*"([^"]*)"', choices):
            classes["button." + axis + "." + key.strip('"')] = value

    select = component("select")
    parts = dict(re.findall(r'function (Select\w*)\b(.*?)(?=\nfunction|\nexport)', select, re.S))
    for name, slot in (("Select", "base"), ("SelectTrigger", "trigger"), ("SelectValue", "value"),
                       ("SelectPopover", "popup"), ("SelectList", "list"), ("SelectItem", "item")):
        classes["select." + slot] = capture(r'className=\{cn\(\s*"([^"]+)"', parts[name])
    classes["select.trigger_icon"] = capture(r'className="([^"]+)"', parts["SelectTrigger"])
    text, indicator, check = re.findall(r'className="([^"]+)"', parts["SelectItem"])
    for name, value in (("text", text), ("indicator", indicator), ("check", check)):
        classes["select." + name] = value
    # Move upstream's data-size selectors into the typed tv! size axis.
    trigger = classes["select.trigger"].split()
    for size in ("sm", "default"):
        prefix = f"data-[size={size}]:"
        classes["select.size." + size] = " ".join(x[len(prefix):] for x in trigger if x.startswith(prefix))
    classes["select.trigger"] = " ".join(x for x in trigger if not x.startswith("data-[size="))

    # JSX attributes and CVA variants can span nested calls and multiple literals.
    # Key an element by its function and tag so additional unrelated siblings do
    # not change a template's mapping. Retain only styles used by the Rust port.
    ast = json.loads(subprocess.check_output([
        "node", str(Path(__file__).with_name("read-registry.cjs")), str(source), style
    ]))
    extra = {}
    for family, item in ast.items():
        for fn, nodes in item["functions"].items():
            counts = {}
            for node in nodes:
                tag = node["tag"].replace(".", "_")
                counts[tag] = counts.get(tag, 0) + 1
                key = f"{family}.{fn}.{tag}{counts[tag]}"
                bases = [item["recipes"][v]["base"] for v in node["recipes"]]
                extra[key] = " ".join(x for x in [*bases, node["classes"]] if x)
        for name, recipe in item["recipes"].items():
            extra[f"{family}.{name}.base"] = recipe["base"]
            for axis, values in recipe.get("variants", {}).items():
                for choice, value in values.items():
                    extra[f"{family}.{name}.{axis}.{choice}"] = value
    referenced = {
        key for template in (registry / "templates").glob("*.rs")
        for key in re.findall(r"\{\{([^{}|]+)(?:\|[^{}]*)?\}\}", template.read_text())
    }
    for key in sorted(referenced - classes.keys()):
        classes[key] = primitive_classes(key, extra[key])
    # A new upstream CVA choice must reach a Rust recipe before a refresh
    # succeeds. Button predates the general extractor and uses shorter keys.
    for family, item in ast.items():
        for recipe_name, recipe in item["recipes"].items():
            prefix = "button" if (family, recipe_name) == ("button", "buttonVariants") else f"{family}.{recipe_name}"
            for axis, choices in recipe.get("variants", {}).items():
                for choice, value in choices.items():
                    key = f"{prefix}.{axis}.{choice}"
                    if value and key not in referenced:
                        raise ValueError(f"{style}: no Rust recipe for upstream variant {key}")
    styles[style] = classes
save("styles.json", styles)
