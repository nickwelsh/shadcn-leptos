module.exports = ({add}) => {
  for (const family of ['checkbox','switch']) {
    const checked = family === 'checkbox' ? 'default_selected' : 'default_checked';
    add(family, 'api-form',
      `html::form().child((
        ${family}::${family}().name("choice").value("accepted").required(true).child(html::span().class("sr-only").child("Accept")),
        ${family}::${family}().name("omitted").value("disabled").${checked}(true).disabled(true).child(html::span().class("sr-only").child("Disabled"))))`,
      `<form><UI.${family === 'checkbox' ? 'Checkbox' : 'Switch'} name="choice" value="accepted" isRequired validationBehavior="native"><span className="sr-only">Accept</span></UI.${family === 'checkbox' ? 'Checkbox' : 'Switch'}><UI.${family === 'checkbox' ? 'Checkbox' : 'Switch'} name="omitted" value="disabled" defaultSelected isDisabled><span className="sr-only">Disabled</span></UI.${family === 'checkbox' ? 'Checkbox' : 'Switch'}></form>`);
  }
  add('button','api-anchor',
    `button::button().variant(button::ButtonVariant::Link).href("#button-target").child("Read docs")`,
    `<UI.LinkButton variant="link" href="#button-target">Read docs</UI.LinkButton>`);
  add('item','api-anchor',
    `item::item().variant(item::ItemVariant::Outline).href("#item-target").child("Read docs")`,
    `<UI.Item variant="outline" href="#item-target">Read docs</UI.Item>`);
  add('table','api-grid-selection-sort',
    `{use table::*;
      let selection = RwSignal::new(Vec::<String>::new());
      let sort = RwSignal::new(None::<TableSort>);
      let header = table_header().child(html::tr().child((
        table_head().attr("data-column-key", "name").attr("data-sortable", "true").child("Name"),
        table_head().child("Count"))));
      let body = table_body().child((
        table_row().attr("data-row-key", "tea").child((table_cell().child("Tea"),table_cell().child("3"))),
        table_row().attr("data-row-key", "coffee").child((table_cell().child("Coffee"),table_cell().child("7")))));
      let grid = table_container().child(table().selection_mode(TableSelectionMode::Multiple)
        .selected_keys(selection).on_selection_change(move |v| selection.set(v))
        .sort_descriptor(sort).on_sort_change(move |v| sort.set(Some(v)))
        .attr("aria-label", "Orders").child((header,body)));
      (grid, html::output().child(move || format!("{}|{}", selection.get().join(","), sort.get().map(|s| format!("{}:{}",s.column,if s.ascending {"ascending"} else {"descending"})).unwrap_or_default()))) }`,
    `{React.createElement(function Orders() {
      const [keys,setKeys] = React.useState(new Set()); const [sort,setSort] = React.useState(undefined);
      return <><UI.Table aria-label="Orders" selectionMode="multiple" selectionBehavior="toggle" selectedKeys={keys} onSelectionChange={setKeys} sortDescriptor={sort} onSortChange={setSort}>
        <UI.TableHeader><UI.TableHead id="name" isRowHeader allowsSorting>Name</UI.TableHead><UI.TableHead id="count">Count</UI.TableHead></UI.TableHeader>
        <UI.TableBody><UI.TableRow id="tea"><UI.TableCell>Tea</UI.TableCell><UI.TableCell>3</UI.TableCell></UI.TableRow><UI.TableRow id="coffee"><UI.TableCell>Coffee</UI.TableCell><UI.TableCell>7</UI.TableCell></UI.TableRow></UI.TableBody>
      </UI.Table><output>{[...keys].join(',')}|{sort ? sort.column+':'+sort.direction : ''}</output></>;
    })}`);
};
