// Resolve each role from the pinned shadcn component, then render the same
// icon package that Create installs. Iconify assets can have different paths,
// default dimensions and stroke widths, even when they have the same name.
const fs = require('node:fs');
const path = require('node:path');
const deps = require('node:module').createRequire(require.resolve('../tests/package.json'));
const {createElement} = deps('react');
const {renderToStaticMarkup} = deps('react-dom/server');
const assert = require('node:assert/strict');
const upstream = process.argv[2];
if (!upstream) throw Error('Usage: node tools/import-icons.cjs UPSTREAM_CHECKOUT [--check]');
const roles = {
  select: {SELECT_ITEM_CHECK:'Check', SELECT_TRIGGER:'ChevronDown'},
  'code-block': {CODE_BLOCK_COPY:'Copy', CODE_BLOCK_COPIED:'Check'},
  sidebar: {SIDEBAR_TOGGLE:'PanelLeft'}, breadcrumb: {BREADCRUMB_SEPARATOR:'ChevronRight', BREADCRUMB_MORE:'MoreHorizontal'},
  spinner: {SPINNER:'Loader2'}, 'native-select': {NATIVE_SELECT_TRIGGER:'ChevronDown'},
  accordion: {ACCORDION_EXPAND:'ChevronDown', ACCORDION_COLLAPSE:'ChevronUp'}, checkbox: {CHECKBOX_CHECK:'Check'},
  calendar: {CALENDAR_PREVIOUS:'ChevronLeft', CALENDAR_NEXT:'ChevronRight'},
  combobox: {COMBOBOX_REMOVE:'X', COMBOBOX_TRIGGER:'ChevronDown', COMBOBOX_CHECK:'Check'},
  toast: {TOAST_CLOSE:'X'}, dialog: {DIALOG_CLOSE:'X'},
  sonner: {SONNER_SUCCESS:'CircleCheck', SONNER_ERROR:'OctagonX', SONNER_INFO:'Info', SONNER_WARNING:'TriangleAlert', SONNER_LOADING:'Loader2'},
  'dropdown-menu': {DROPDOWN_MENU_CHECK:'Check', DROPDOWN_MENU_SUBMENU:'ChevronRight'},
  'context-menu': {CONTEXT_MENU_CHECK:'Check', CONTEXT_MENU_SUBMENU:'ChevronRight'},
  'navigation-menu': {NAVIGATION_MENU_EXPAND:'ChevronDown'}, carousel: {CAROUSEL_PREVIOUS:'ChevronLeft', CAROUSEL_NEXT:'ChevronRight'},
  'message-scroller': {MESSAGE_SCROLLER_END:'ArrowDown'}, command: {COMMAND_SEARCH:'Search', COMMAND_CHECK:'Check'},
  'input-otp': {INPUT_OTP_SEPARATOR:'Minus'}, trace: {TRACE_EXPAND:'ChevronRight'},
};
const libraries = {
  lucide: deps('./node_modules/lucide-react/dist/esm/lucide-react.js'), tabler: deps('@tabler/icons-react'),
  phosphor: deps('./node_modules/@phosphor-icons/react/dist/index.es.js'), remixicon: deps('@remixicon/react'),
  hugeicons: deps('./node_modules/@hugeicons/core-free-icons/dist/esm/index.js'),
};
const file = path.join(__dirname, '../registry/icons.json');
const registry = JSON.parse(fs.readFileSync(file, 'utf8'));
const assets = new Map(), changed = [];
for (const [family, slots] of Object.entries(roles)) {
  const base = ['toast','navigation-menu'].includes(family) ? 'base' : 'aria';
  const source = fs.readFileSync(path.join(upstream,'apps/v4/registry/bases',base,'ui',family+'.tsx'),'utf8');
  const tags = source.match(/<IconPlaceholder\b[^>]+\/>/gs) || [];
  for (const [role,lucide] of Object.entries(slots)) {
    const tag = tags.find(t=>t.includes(`lucide="${lucide}Icon"`));
    assert.ok(tag,`${family}: missing ${lucide}Icon`);
    for (const [library, icons] of Object.entries(libraries)) {
      const icon = registry[library][role];
      const name = tag.match(new RegExp(`${library}="(\\w+)"`))[1];
      assert.ok(icons[name],`${family}: no ${library} export ${name}`);
      const element = library==='hugeicons' ? createElement(deps('@hugeicons/react').HugeiconsIcon,{icon:icons[name],strokeWidth:2}) :
        createElement(icons[name],library==='phosphor' ? {strokeWidth:2} : {});
      const svg = renderToStaticMarkup(element).replace(/ class="[^"]*"/, '');
      if (assets.has(icon.file)) assert.equal(svg, assets.get(icon.file),`Conflicting artwork for ${icon.file}`);
      assets.set(icon.file,svg);
      if (icon.svg !== svg) changed.push(`${library}/${role}`);
      icon.svg = svg;
    }
  }
}
for (const icons of Object.values(registry)) {
  assert.deepEqual(Object.keys(icons).sort(),Object.values(roles).flatMap(Object.keys).sort());
}
if (process.argv.includes('--check')) {
  assert.deepEqual(changed,[], 'Installed artwork differs from upstream: '+changed.join(', '));
} else {
  fs.writeFileSync(file, JSON.stringify(registry, null, 2) + '\n');
}
console.log(`Verified ${Object.keys(registry.lucide).length} icon roles across ${Object.keys(libraries).length} libraries`);
