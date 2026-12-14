const cases = [];
const pascal = value => value.split('-').map(part => part[0].toUpperCase() + part.slice(1)).join('');
function add(family, name, rust, jsx) {
  const id = `${family}/${name}`;
  if (cases.some(c => c.id === id)) throw new Error(`Duplicate case: ${id}`);
  cases.push({family, name, id, rust, jsx});
}

for (const variant of ['default', 'outline', 'secondary', 'ghost', 'destructive', 'link']) {
  for (const size of ['default', 'xs', 'sm', 'lg', 'icon', 'icon-xs', 'icon-sm', 'icon-lg']) {
    const label = size.startsWith('icon') ? '+' : 'Save';
    add('button', `${variant}-${size}`,
      `button::button().variant(button::ButtonVariant::${pascal(variant)}).size(button::ButtonSize::${pascal(size)}).child("${label}")`,
      `<UI.Button variant="${variant}" size="${size}">${label}</UI.Button>`);
  }
}
add('button', 'disabled', 'button::button().disabled(true).child("Save")', '<UI.Button isDisabled>Save</UI.Button>');
for (const size of ['sm', 'default']) {
  add('select', size,
    `select::select("fruit-${size}", "Fruit").size(select::SelectSize::${pascal(size)}).placeholder("Choose fruit").options([select::SelectOption::new("a", "Apple"), select::SelectOption::new("b", "Pear")])`,
    `<UI.Select aria-label="Fruit" placeholder="Choose fruit"><UI.SelectTrigger size="${size}"><UI.SelectValue/></UI.SelectTrigger><UI.SelectContent><UI.SelectItem id="a">Apple</UI.SelectItem><UI.SelectItem id="b">Pear</UI.SelectItem></UI.SelectContent></UI.Select>`);
}
add('scroll-area', 'content', 'scroll_area::scroll_area().child("Scroll content")', '<UI.ScrollArea>Scroll content</UI.ScrollArea>');
add('scroll-area', 'overflow', 'scroll_area::scroll_area().class("h-20".to_owned()).child(html::div().class("h-56").child("Notes"))', '<UI.ScrollArea className="h-20"><div className="h-56">Notes</div></UI.ScrollArea>');
add('code-block', 'copy', 'code_block::code_block().child(code_block::code_block_copy_button("cargo test"))', '<UI.CodeBlock><UI.CodeBlockCopyButton value="cargo test"/></UI.CodeBlock>');
for (const variant of ['default', 'destructive']) for (const size of ['default', 'sm']) {
  for (const line of ['default', 'added', 'removed', 'highlighted']) {
    add('code-block', `${variant}-${size}-${line}`,
      `code_block::code_block().size(code_block::CodeBlockSize::${pascal(size)}).variant(code_block::CodeBlockVariant::${pascal(variant)}).child((code_block::code_block_header().child(code_block::code_block_title().child("main.rs")), code_block::code_block_content().child(code_block::code_block_line().variant(code_block::CodeBlockLineVariant::${pascal(line)}).child("fn main() {}"))))`,
      `<UI.CodeBlock size="${size}" variant="${variant}"><UI.CodeBlockHeader><UI.CodeBlockTitle>main.rs</UI.CodeBlockTitle></UI.CodeBlockHeader><UI.CodeBlockContent><UI.CodeBlockLine variant="${line}">{'fn main() {}'}</UI.CodeBlockLine></UI.CodeBlockContent></UI.CodeBlock>`);
  }
}
require('./layout.cjs')({add,pascal});
require('./controls.cjs')({add,pascal});
require('./parts.cjs')({add,pascal});
require('./collections.cjs')({add,pascal});
require('./modals.cjs')({add,pascal});
require('./text.cjs')({add,pascal});
require('./data.cjs')({add,pascal});
require('./overlays.cjs')({add,pascal});
require('./complex.cjs')({add,pascal});
require('./everyday-api.cjs')({add,pascal});
for (const group of ['state','collection','date','layout','navigation','overlay','presentation']) {
  require(`./${group}-api.cjs`)({add,pascal});
}
const filter = process.env.PARITY_FAMILIES?.split(',');
for (const family of filter || []) {
  if (!cases.some(c => c.family === family)) throw new Error(`No paired cases for ${family}`);
}
module.exports = filter ? cases.filter(c => filter.includes(c.family)) : cases;
