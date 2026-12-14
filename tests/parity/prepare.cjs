// Render both public APIs. Only the reference imports shadcn's TSX and official
// build-time style transforms; it never reads the Rust registry's class lists.
const fs = require('node:fs');
const path = require('node:path');
const esbuild = require('esbuild');
const {Project, SyntaxKind, Node} = require('ts-morph');
const cases = require('./cases.cjs');
const [app, upstream, style, library = 'lucide'] = process.argv.slice(2);
const families = [...new Set(cases.map(c => c.family))];
const ref = path.join(app, 'reference');
fs.mkdirSync(ref, {recursive:true});
const write = (file, value) => fs.writeFileSync(file, value);
const read = file => fs.readFileSync(file, 'utf8');
const modules = path.resolve(__dirname, '../node_modules');
const quote = JSON.stringify;

async function main() {
  write(path.join(ref,'cases.json'),JSON.stringify(cases.map(({id,name,family})=>({id,name,family}))));
  write(path.join(app, 'src/lib.rs'), `pub mod components;
use crate::components::ui::*;
use leptos::{html, prelude::*};
pub fn app() -> impl IntoView {
    for_family(&std::env::var("PARITY_FAMILY").expect("missing PARITY_FAMILY"))
}
fn for_family(family: &str) -> Vec<AnyView> {
    match family {
        ${families.map(f => `${quote(f)} => vec![${cases.flatMap((c,i) => c.family === f ? [`case_${i}()`] : []).join(',')}],`).join('\n')}
        _ => panic!("unknown fixture family: {family}"),
    }
}
${cases.map((c,i) => `fn case_${i}() -> AnyView { html::section().attr("data-case", ${quote(c.id)}).child(${c.rust}).into_any() }`).join('\n')}
#[cfg(all(feature="hydrate", target_arch="wasm32"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate(family: String) {
    std::panic::set_hook(Box::new(|info| leptos::logging::error!("{info}")));
    leptos::mount::hydrate_body(move || for_family(&family));
}
`);
  const src = path.join(upstream, 'packages/shadcn/src/styles');
  const tooling = path.join(ref, 'transform.cjs');
  const registry = path.join(upstream, 'apps/v4/registry');
  fs.symlinkSync(modules, path.join(ref, 'node_modules'), 'dir');
  await esbuild.build({stdin:{contents:`export {transformStyle} from './transform.ts'; export {createStyleMap} from './create-style-map.ts'; export {THEMES} from ${quote(path.join(registry,'themes.ts'))}`,resolveDir:src},
    bundle:true, platform:'node', format:'cjs', packages:'external', outfile:tooling});
  const {createStyleMap, transformStyle, THEMES} = require(tooling);
  const palette = THEMES.find(t=>t.name==='neutral').cssVars;
  const css = require('postcss').parse(read(path.join(app,'style/tailwind.css')));
  for (const [mode,selector] of [['light',':root'],['dark','.dark']]) {
    const tokens = {};
    css.walkRules(selector,rule=>rule.walkDecls(/^--/,d=>tokens[d.prop.slice(2)]=d.value));
    require('node:assert/strict').deepEqual(tokens,palette[mode],`${style}: installed ${mode} tokens differ from shadcn`);
  }
  const map = createStyleMap(read(path.join(registry, `styles/style-${style}.css`)));
  const registryName = family => ['navigation-menu','menubar','toast'].includes(family) ? `base-${family}` : family;
  const pending = new Set(['button', ...families.map(registryName)]);
  if (families.includes('select')) pending.add('base-select');
  if (families.includes('scroll-area')) pending.add('base-scroll-area');
  const icons = new Set();
  for (const module of pending) {
    const composition = {'data-table':['table','input','button'], 'date-picker':['calendar','popover','button']}[module];
    if (composition) {
      for (const part of composition) pending.add(part);
      write(path.join(ref,`${module}.tsx`),composition.map(part=>`export * from './${part}';`).join('\n'));
      continue;
    }
    if (module === 'typography') {
      const names = new Set(cases.filter(c => c.family === module).map(c => c.name === 'api-table' ? 'table' : c.name));
      const examples = [...names].map(name => read(path.join(upstream, `apps/v4/examples/aria/typography-${name}.tsx`)));
      write(path.join(ref,'typography.tsx'), examples.join('\n'));
      continue;
    }
    const base = module.startsWith('base-') ? 'base' : 'aria';
    const family = module.replace(/^base-/,'');
    let code = await transformStyle(read(path.join(registry, `bases/${base}/ui/${family}.tsx`)), {styleMap:map});
    if (family === 'drawer') {
      // The custom-overlay recipe composes Base primitives independently, but
      // keeps the styled popup that DrawerContent normally supplies.
      const source = new Project({useInMemoryFileSystem:true}).createSourceFile('drawer.tsx',code);
      const popup = source.getFunctionOrThrow('DrawerContent').getDescendantsOfKind(SyntaxKind.JsxOpeningElement)
        .find(node=>node.getTagNameNode().getText()==='DrawerPrimitive.Popup');
      const classes = popup.getAttribute('className').getInitializer().getExpression().getArguments()
        .filter(Node.isStringLiteral).map(node=>node.getLiteralText()).join(' ');
      if (!classes) throw new Error('Missing upstream Drawer popup classes');
      code += `\nexport const parityDrawerPopupClassName = ${quote(classes)};\n`;
    }
    if (family === 'sidebar') {
      fs.copyFileSync(path.join(registry,'bases/aria/hooks/use-mobile.ts'),path.join(ref,'use-mobile.ts'));
      code = code.replace('@/registry/bases/aria/hooks/use-mobile','./use-mobile');
    }
    code = code.replaceAll(/@\/registry\/bases\/(aria|base)\/ui\/([\w-]+)/g, (_, base, name) => {
      const dependency = base === 'base' ? `base-${name}` : name;
      pending.add(dependency); return `./${dependency}`;
    }).replaceAll('@/app/(create)/components/icon-placeholder', './icons').replaceAll('cn-font-heading','font-heading');
    for (const [,name] of code.matchAll(new RegExp(`${library}="(\\w+)"`,'g'))) icons.add(name);
    write(path.join(ref, `${module}.tsx`), code);
  }
  const iconPackage = {lucide:'lucide-react', tabler:'@tabler/icons-react',hugeicons:'@hugeicons/core-free-icons',phosphor:'@phosphor-icons/react',remixicon:'@remixicon/react'}[library];
  write(path.join(ref, 'icons.tsx'), `import {${[...icons]}} from ${quote(iconPackage)};
${library==='hugeicons' ? "import {HugeiconsIcon} from '@hugeicons/react';" : ''}
const icons = {${[...icons]}};
export function IconPlaceholder({lucide,tabler,hugeicons,phosphor,remixicon,...props}) { const Icon = icons[${library}]; return ${library==='hugeicons' ? '<HugeiconsIcon icon={Icon} strokeWidth={2} {...props}/>' : `<Icon ${library==='phosphor'?'strokeWidth={2}':''} {...props}/>`}; }`);
  write(path.join(ref, 'app.tsx'), `import {createRoot} from 'react-dom/client'; import * as React from 'react'; import * as Button from './button'; import {CalendarDate} from '@internationalized/date'; import {Autocomplete, I18nProvider} from 'react-aria-components';
${families.map((f,i) => `import * as UI${i} from './${registryName(f)}';`).join('\n')}
const family = document.body.dataset.family;
createRoot(document.querySelector('main')).render(<>${families.map((f,i) => `{family === ${quote(f)} && <>${cases.filter(c => c.family === f).map(c => `<section data-case=${quote(c.id)}>${c.jsx.replaceAll('UI.',`UI${i}.`)}</section>`).join('\n')}</>}`).join('\n')}</>);`);
  await esbuild.build({entryPoints:[path.join(ref,'app.tsx')], outfile:path.join(ref,'app.js'), bundle:true,
    jsx:'automatic', define:{'process.env.NODE_ENV':'"production"'}});
}
main().catch(e => { console.error(e); process.exitCode=1; });
