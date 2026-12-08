const outline = name => `button::button().variant(button::ButtonVariant::Outline).child("${name}")`;
const button = name => `<Button.Button variant="outline">${name}</Button.Button>`;

module.exports = ({add, pascal}) => {
  for (const side of ['bottom', 'top']) {
    const title = `Delivery ${side}`;
    add('popover', side,
      `popover::popover("${title}").placement(popover::PopoverPlacement::${pascal(side)}).child(popover::popover_header().child((popover::popover_title().child("Delivery estimate"),popover::popover_description().child("Two business days"))))`,
      `<UI.PopoverTrigger>${button(title)}<UI.Popover aria-label="${title}" placement="${side}"><UI.PopoverHeader><UI.PopoverTitle>Delivery estimate</UI.PopoverTitle><UI.PopoverDescription>Two business days</UI.PopoverDescription></UI.PopoverHeader></UI.Popover></UI.PopoverTrigger>`);
  }
  add('hover-card', 'preview',
    `hover_card::hover_card("Author preview", ${outline('Preview author')}).child(html::a().href("#author").child("Author biography"))`,
    `<UI.HoverCardTrigger>${button('Preview author')}<UI.HoverCard aria-label="Author preview"><a href="#author">Author biography</a></UI.HoverCard></UI.HoverCardTrigger>`);
  add('tooltip', 'description',
    'tooltip::tooltip("Save the document").child(html::button().r#type("button").child("Quick save"))',
    '<UI.TooltipTrigger><button type="button">Quick save</button><UI.Tooltip>Save the document</UI.Tooltip></UI.TooltipTrigger>');

  for (const family of ['dropdown-menu', 'context-menu']) {
    const menu = family.replaceAll('-', '_'), ui = `UI.${pascal(family)}`;
    for (const mode of ['actions','multiple','single','submenu']) {
      const trigger = `${family === 'dropdown-menu' ? 'Actions' : 'Canvas'} ${mode}`;
      const rustTrigger = family === 'context-menu' ? `${menu}("${trigger}",${outline(trigger)})` : `${menu}("${trigger}")`;
      let body, jsx, props = '';
      if (mode === 'actions') {
        body = `(${menu}_group().child((${menu}_label().child("Document"), ${menu}_item("rename").child("Rename"), ${menu}_item("archive").disabled(true).child("Archive"))), ${menu}_separator(), ${menu}_item("delete").inset(true).variant(${pascal(family)}ItemVariant::Destructive).child("Delete"))`;
        jsx = `<${ui}Group><${ui}Label>Document</${ui}Label><${ui}Item id="rename">Rename</${ui}Item><${ui}Item id="archive" isDisabled>Archive</${ui}Item></${ui}Group><${ui}Separator/><${ui}Item id="delete" inset variant="destructive">Delete</${ui}Item>`;
      } else if (mode === 'submenu') {
        body = `${menu}_sub("export", "Export").child(${menu}_item("pdf").child("PDF document"))`;
        jsx = `<${ui}Sub><${ui}SubTrigger id="export">Export</${ui}SubTrigger><${ui}SubContent aria-label="Export"><${ui}Item id="pdf">PDF document</${ui}Item></${ui}SubContent></${ui}Sub>`;
      } else {
        const multi = mode === 'multiple';
        const items = multi ? [['pin','Pin'],['star','Star']] : [['list','List'],['grid','Grid']];
        body = `{ let selected = RwSignal::new("list".to_owned()); (${items.map(([key,label],i) =>
          `${menu}_${multi ? 'checkbox' : 'radio'}_item("${key}", ${multi ? `RwSignal::new(${i === 0})` : 'selected'}).child("${label}")`).join(',')}) }`;
        if (multi) body = body.replace('let selected = RwSignal::new("list".to_owned()); ', '');
        props = ` selectionMode="${mode}" selectedKeys={keys} onSelectionChange={setKeys}`;
        jsx = items.map(([key,label]) => `<${ui}Item id="${key}">${label}</${ui}Item>`).join('');
      }
      const tree = `<${ui}Trigger>${button(trigger)}<${ui} aria-label="${trigger}"${props}>${jsx}</${ui}></${ui}Trigger>`;
      // Like the Rust signals, selected keys belong to the menu's owner.
      // Local uncontrolled menu state is discarded when a RAC portal closes.
      add(family, mode, `{ use ${menu}::*; ${rustTrigger}.child(${body}) }`,
        props ? `{React.createElement(function MenuExample() {const [keys,setKeys] = React.useState(new Set(['${mode === 'multiple' ? 'pin' : 'list'}'])); return ${tree};})}` : tree);
    }
  }
  add('menubar', 'editor',
    `{ use menubar::*; menubar().child((menubar_menu("File").child((menubar_item("new").child("New document"),menubar_separator(),menubar_item("print").child("Print"))),menubar_menu("Edit").child(menubar_item("undo").child("Undo")))) }`,
    '<UI.Menubar><UI.MenubarMenu><UI.MenubarTrigger>File</UI.MenubarTrigger><UI.MenubarContent><UI.MenubarItem>New document</UI.MenubarItem><UI.MenubarSeparator/><UI.MenubarItem>Print</UI.MenubarItem></UI.MenubarContent></UI.MenubarMenu><UI.MenubarMenu><UI.MenubarTrigger>Edit</UI.MenubarTrigger><UI.MenubarContent><UI.MenubarItem>Undo</UI.MenubarItem></UI.MenubarContent></UI.MenubarMenu></UI.Menubar>');
};
