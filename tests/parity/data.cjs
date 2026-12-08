// Picker and data-table are compositions. Their UI namespaces re-export the
// actual Aria calendar/popover/button and table/input/button, respectively.
module.exports = ({add}) => {
  const date = 'new CalendarDate(2024, 2, 15)';
  const rustDate = 'calendar::DateValue::new(2024, 2, 15)';
  const component = (name, body) => `{React.createElement(function ${name}() { ${body} })}`;
  for (const name of ['leap-month', 'disabled', 'unavailable', 'range']) {
    const range = name === 'range';
    const rust = range
      ? `calendar::range_calendar(${rustDate}, move |r| result.set(format!("{}–{}", r.start.day, r.end.day)))`
      : `calendar::calendar().default_value(${rustDate})${name === 'disabled' ? '.disabled(true)' : name === 'unavailable' ? '.is_date_unavailable(|d| d.day == 16)' : ''}.on_select(move |d| result.set(d.day.to_string())).render()`;
    add('calendar', name, `{ let result = RwSignal::new(String::new()); (${rust}, html::output().child(move || result.get())) }`,
      component('CalendarCase', `const [result, set] = React.useState(''); return <>${range
        ? `<UI.RangeCalendar defaultFocusedValue={${date}} onChange={r => set(r.start.day + '–' + r.end.day)}/>`
        : `<UI.Calendar defaultValue={${date}}${name === 'disabled' ? ' isDisabled' : name === 'unavailable' ? ' isDateUnavailable={date => date.day === 16}' : ''} onChange={d => set(String(d.day))}/>`}<output>{result}</output></>`));
  }

  // Keep the Rust builder's prompt, ISO display, close-on-select, and optional
  // form field. The calendar, overlay and trigger are the date-picker-basic parts.
  for (const filled of [false, true]) {
    add('date-picker', filled ? 'selected' : 'prompt',
      `{let result = RwSignal::new(String::new()); (date_picker::date_picker("Pick a date")${filled ? `.default_value(${rustDate})` : ''}.name("appointment").on_change(move |d| result.set(d.day.to_string())).render(), html::output().child(move || result.get()))}`,
      component('PickerCase', `const [value,setValue] = React.useState(${filled ? date : 'null'}); const [open,setOpen] = React.useState(false); const [result,setResult] = React.useState(''); return <><UI.PopoverTrigger isOpen={open} onOpenChange={setOpen}><UI.Button variant="outline">{value ? value.toString() : 'Pick a date'}</UI.Button><UI.Popover placement="bottom start" aria-label="Pick a date"><UI.Calendar value={value} onChange={d => {setValue(d); setResult(String(d.day)); setOpen(false)}}/></UI.Popover></UI.PopoverTrigger><input type="hidden" name="appointment" value={value?.toString() || ''}/><output>{result}</output></>`));
  }

  const rows = [['Zoe','Paris'], ['Ada','Lima'], ['Bo','Paris']];
  for (const name of ['paged', 'empty']) {
    const data = name === 'empty' ? [] : rows;
    add('data-table', name,
      `data_table::data_table("People", ["Name", "City"]).page_size(2).rows(${data.length ? JSON.stringify(data) : 'Vec::<[&str; 2]>::new()'})`,
      component('PeopleTable', `const rows = ${JSON.stringify(data)}, columns = ['Name','City'];
        const [query, filter] = React.useState(''), [page, go] = React.useState(0), [sort, setSort] = React.useState(undefined);
        const visible = rows.filter(r => r.some(c => c.toLowerCase().includes(query.toLowerCase())));
        if (sort) { const col = columns.indexOf(sort.column); visible.sort((a,b) => a[col].localeCompare(b[col]) * (sort.direction === 'ascending' ? 1 : -1)); }
        const pages = Math.max(1, Math.ceil(visible.length / 2));
        return <div className="w-full"><div className="flex items-center py-4"><UI.Input type="search" aria-label="Filter People" className="max-w-sm" value={query} onChange={e => {filter(e.target.value);go(0)}}/></div>
          <div className="overflow-hidden rounded-md border"><UI.Table aria-label="People" sortDescriptor={sort} onSortChange={s => {setSort(s);go(0)}}><UI.TableHeader>{columns.map((col,i) => <UI.TableHead id={col} key={col} isRowHeader={i === 0} allowsSorting>{col}</UI.TableHead>)}</UI.TableHeader>
          <UI.TableBody renderEmptyState={() => 'No results.'}>{visible.slice(page*2,page*2+2).map(row => <UI.TableRow key={row[0]} id={row[0]}>{row.map((c,i) => <UI.TableCell key={i}>{c}</UI.TableCell>)}</UI.TableRow>)}</UI.TableBody></UI.Table></div>
          <div className="flex items-center justify-end space-x-2 py-4"><span role="status" className="flex-1 text-sm text-muted-foreground">Page {page+1} of {pages}</span><div className="space-x-2"><UI.Button variant="outline" size="sm" isDisabled={page === 0} onPress={() => go(page-1)}>Previous</UI.Button><UI.Button variant="outline" size="sm" isDisabled={page+1 >= pages} onPress={() => go(page+1)}>Next</UI.Button></div></div></div>`));
  }

  const options = [['par','Paris'], ['lyo','Lyon'], ['lil','Lille']];
  for (const name of ['single', 'selected', 'disabled', 'multiple', 'controlled']) {
    const multiple = name === 'multiple', controlled = name === 'controlled';
    const initial = name === 'single' ? [] : multiple ? ['par','lyo'] : ['par'];
    const valueProp = controlled ? 'value="par"' : `defaultValue={${JSON.stringify(multiple ? initial : initial[0] ?? null)}}`;
    const builder = `combobox::combobox("cities-${name}", "Cities")${multiple ? '.multiple(true)' : ''}${name === 'disabled' ? '.disabled(true)' : ''}${controlled ? '.value(Signal::derive(|| vec!["par".into()]))' : initial.length ? `.default_value(${JSON.stringify(initial)})` : ''}`;
    add('combobox', name, `{let result = RwSignal::new(String::new()); (${builder}.on_change(move |keys| result.set(keys.join(","))).options([${options.map(([k,v])=>`combobox::ComboBoxItem::new("${k}","${v}")`).join(',')}]),html::output().child(move || result.get()))}`,
      component('Cities', `const [result,set] = React.useState(''); return <><UI.Combobox allowsEmptyCollection aria-label="Cities" ${valueProp}${multiple ? ' selectionMode="multiple"' : ''}${name === 'disabled' ? ' isDisabled' : ''} onChange={v => set(Array.isArray(v) ? v.join(',') : String(v || ''))}>
        ${multiple ? '<UI.ComboboxChips><UI.ComboboxChipList>{v => <UI.ComboboxChip id={v.key}>{v.label}</UI.ComboboxChip>}</UI.ComboboxChipList><UI.ComboboxChipsInput/></UI.ComboboxChips>' : `<UI.ComboboxInput${name === 'disabled' ? ' disabled' : ''}/>`}
        <UI.ComboboxContent><UI.ComboboxList renderEmptyState={() => <UI.ComboboxEmpty>No results found.</UI.ComboboxEmpty>}>${options.map(([k,v]) => `<UI.ComboboxItem id="${k}" value={{key:'${k}',label:'${v}'}}>${v}</UI.ComboboxItem>`).join('')}</UI.ComboboxList></UI.ComboboxContent></UI.Combobox><output>{result}</output></>`));
  }

  for (const name of ['actions', 'empty']) {
    const commands = name === 'empty' ? [] : [['open','Open file'], ['save','Save file'], ['close','Close window']];
    add('command', name, `{let result = RwSignal::new(String::new()); (command::command("palette-${name}","Commands", move |key| result.set(key)).items([${commands.map(([k,v])=>`command::CommandEntry::new("${k}", "${v}")`).join(',')}]),html::output().child(move || result.get()))}`,
      component('Palette', `const [result, set] = React.useState(''); return <><UI.Command><UI.CommandInput aria-label="Commands"/><UI.CommandList aria-label="Commands" onAction={k => set(String(k))} renderEmptyState={() => <UI.CommandEmpty>No results found.</UI.CommandEmpty>}>${commands.map(([k,v])=>`<UI.CommandItem id="${k}">${v}</UI.CommandItem>`).join('')}</UI.CommandList></UI.Command><output>{result}</output></>`));
  }
};
