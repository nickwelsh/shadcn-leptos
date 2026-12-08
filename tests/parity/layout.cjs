module.exports = ({ add, pascal }) => {
  function pair(family, name, rust, jsx) {
    const mod = family.replaceAll('-', '_')
    add(family, name, `{ use crate::components::ui::${mod}::*; ${rust} }`, jsx)
  }

  // Exercise omitted props separately: an explicit default need not emit the same attributes.
  function matrix(family, axes, expressions) {
    const rows = axes.reduce((rows, axis) => rows.flatMap(row => axis.map(v => [...row, v])), [[]])
    for (const row of [[], ...rows]) pair(family, row.join('-') || 'implicit', ...expressions(...row))
  }
  const set = (prop, type, value) => value === undefined ? '' : `.${prop}(${type}::${pascal(value)})`
  const prop = (key, value) => value === undefined ? '' : ` ${key}="${value}"`
  const alignments = ['start', 'end']
  const orientations = ['horizontal', 'vertical']
  const sizes = ['default', 'sm', 'xs']
  const image = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw=='

  matrix('alert', [['default', 'destructive']], variant => [
    `alert()${set('variant', 'AlertVariant', variant)}.child((
      alert_title().child("Upload failed"), alert_description().child("Try a smaller file."),
      alert_action().child(html::button().child("Retry"))))`,
    `<UI.Alert${prop('variant', variant)}><UI.AlertTitle>Upload failed</UI.AlertTitle><UI.AlertDescription>Try a smaller file.</UI.AlertDescription><UI.AlertAction><button>Retry</button></UI.AlertAction></UI.Alert>`,
  ])

  matrix('avatar', [['default', 'sm', 'lg']], size => [
    `avatar_group().child((avatar()${set('size', 'AvatarSize', size)}.child((
      avatar_image("${image}", "Ada"), avatar_fallback().child("AD"), avatar_badge().child("1"))),
      avatar_group_count().child("+2")))`,
    `<UI.AvatarGroup><UI.Avatar${prop('size', size)}><UI.AvatarImage src="${image}" alt="Ada"/><UI.AvatarFallback>AD</UI.AvatarFallback><UI.AvatarBadge>1</UI.AvatarBadge></UI.Avatar><UI.AvatarGroupCount>+2</UI.AvatarGroupCount></UI.AvatarGroup>`,
  ])
  pair('avatar', 'missing-image',
    `avatar().child((avatar_image("", ""), avatar_fallback().child("AD")))`,
    `<UI.Avatar><UI.AvatarImage/><UI.AvatarFallback>AD</UI.AvatarFallback></UI.Avatar>`)

  matrix('attachment', [sizes, orientations, ['idle', 'uploading', 'processing', 'error', 'done'], ['icon', 'image']],
    (size, orientation, state, media) => [
      `attachment_group().child(attachment()${set('size', 'AttachmentSize', size)}${set('orientation', 'AttachmentOrientation', orientation)}${set('state', 'AttachmentState', state)}.child((
        attachment_media()${set('variant', 'AttachmentMediaVariant', media)}.child(${media === 'image' ? `html::img().attr("src", "${image}").attr("alt", "Preview")` : 'html::span().child("PDF")'}),
        attachment_content().child((attachment_title().child("notes.pdf"), attachment_description().child("48 KB"))),
        attachment_actions().child(attachment_action().child("Remove")), attachment_trigger().child("Open"))))`,
      `<UI.AttachmentGroup><UI.Attachment${prop('size', size)}${prop('orientation', orientation)}${prop('state', state)}><UI.AttachmentMedia${prop('variant', media)}>${media === 'image' ? `<img src="${image}" alt="Preview"/>` : '<span>PDF</span>'}</UI.AttachmentMedia><UI.AttachmentContent><UI.AttachmentTitle>notes.pdf</UI.AttachmentTitle><UI.AttachmentDescription>48 KB</UI.AttachmentDescription></UI.AttachmentContent><UI.AttachmentActions><UI.AttachmentAction>Remove</UI.AttachmentAction></UI.AttachmentActions><UI.AttachmentTrigger>Open</UI.AttachmentTrigger></UI.Attachment></UI.AttachmentGroup>`,
    ])

  matrix('badge', [['default', 'secondary', 'destructive', 'outline', 'ghost', 'link']], variant => [
    `badge()${set('variant', 'BadgeVariant', variant)}.child("Draft")`,
    `<UI.Badge${prop('variant', variant)}>Draft</UI.Badge>`,
  ])

  pair('breadcrumb', 'trail',
    `breadcrumb().child(breadcrumb_list().child((
      breadcrumb_item().child((breadcrumb_link().attr("href", "/docs").child("Docs"), breadcrumb_separator())),
      breadcrumb_item().child((breadcrumb_more(), breadcrumb_separator())),
      breadcrumb_item().child(breadcrumb_page().child("Alerts")))))`,
    `<UI.Breadcrumb><UI.BreadcrumbList><UI.BreadcrumbItem><UI.BreadcrumbLink href="/docs">Docs</UI.BreadcrumbLink></UI.BreadcrumbItem><UI.BreadcrumbItem><UI.BreadcrumbEllipsis/></UI.BreadcrumbItem><UI.BreadcrumbItem><UI.BreadcrumbPage>Alerts</UI.BreadcrumbPage></UI.BreadcrumbItem></UI.BreadcrumbList></UI.Breadcrumb>`)

  matrix('bubble', [['default', 'secondary', 'muted', 'tinted', 'outline', 'ghost', 'destructive'], alignments, ['top', 'bottom'], alignments],
    (variant, align, side, reactionsAlign) => [
      `bubble_group().child(bubble()${set('variant', 'BubbleVariant', variant)}${set('align', 'BubbleAlign', align)}.child((
        bubble_content().child("On my way"),
        bubble_reactions()${set('side', 'BubbleReactionsSide', side)}${set('align', 'BubbleReactionsAlign', reactionsAlign)}.child(html::button().child("+1")))))`,
      `<UI.BubbleGroup><UI.Bubble${prop('variant', variant)}${prop('align', align)}><UI.BubbleContent>On my way</UI.BubbleContent><UI.BubbleReactions${prop('side', side)}${prop('align', reactionsAlign)}><button>+1</button></UI.BubbleReactions></UI.Bubble></UI.BubbleGroup>`,
    ])

  matrix('button-group', [orientations, orientations], (orientation, separator) => [
    `button_group()${set('orientation', 'ButtonGroupOrientation', orientation)}.child((
      button_group_text().child("View"), ${separator === 'horizontal' ? 'button_group_separator' : 'button_group_vertical_separator'}(), html::button().child("Week")))`,
    `<UI.ButtonGroup${prop('orientation', orientation)}><UI.ButtonGroupText>View</UI.ButtonGroupText><UI.ButtonGroupSeparator${prop('orientation', separator)}/><button>Week</button></UI.ButtonGroup>`,
  ])

  matrix('card', [['default', 'sm']], size => [
    `card()${set('size', 'CardSize', size)}.child((
      card_header().child((card_title().child("Billing"), card_description().child("Monthly charges"),
        card_action().child(html::button().child("Edit")))),
      card_content().child("No balance due"), card_footer().child("Updated today")))`,
    `<UI.Card${prop('size', size)}><UI.CardHeader><UI.CardTitle>Billing</UI.CardTitle><UI.CardDescription>Monthly charges</UI.CardDescription><UI.CardAction><button>Edit</button></UI.CardAction></UI.CardHeader><UI.CardContent>No balance due</UI.CardContent><UI.CardFooter>Updated today</UI.CardFooter></UI.Card>`,
  ])

  matrix('empty', [['default', 'icon']], variant => [
    `empty().child((empty_header().child((empty_media()${set('variant', 'EmptyMediaVariant', variant)}.child("?"),
      empty_title().child("No results"), empty_description().child("Try another term."))),
      empty_content().child(html::button().child("Clear search"))))`,
    `<UI.Empty><UI.EmptyHeader><UI.EmptyMedia${prop('variant', variant)}>?</UI.EmptyMedia><UI.EmptyTitle>No results</UI.EmptyTitle><UI.EmptyDescription>Try another term.</UI.EmptyDescription></UI.EmptyHeader><UI.EmptyContent><button>Clear search</button></UI.EmptyContent></UI.Empty>`,
  ])

  matrix('field', [['legend', 'label'], ['vertical', 'horizontal', 'responsive']], (variant, orientation) => {
    const id = `field-email-${variant || 'implicit'}-${orientation || 'implicit'}`
    return [
      `field_set().child((field_legend()${set('variant', 'FieldLegendVariant', variant)}.child("Contact"),
        field_group().child(field()${set('orientation', 'FieldOrientation', orientation)}.child((
          field_label().attr("for", "${id}").child("Email"),
          field_content().child((field_title().child("Work address"), html::input().id("${id}"),
            field_description().child("For receipts"), field_error().child("Enter an address"))))))))`,
      `<UI.FieldSet><UI.FieldLegend${prop('variant', variant)}>Contact</UI.FieldLegend><UI.FieldGroup><UI.Field${prop('orientation', orientation)}><UI.FieldLabel htmlFor="${id}">Email</UI.FieldLabel><UI.FieldContent><UI.FieldTitle>Work address</UI.FieldTitle><input id="${id}"/><UI.FieldDescription>For receipts</UI.FieldDescription><UI.FieldError>Enter an address</UI.FieldError></UI.FieldContent></UI.Field></UI.FieldGroup></UI.FieldSet>`,
    ]
  })
  for (const [name, messages] of [
    ['none', []], ['blank', ['']], ['single', ['Required']], ['repeated', ['Required', 'Required']],
    ['multiple', ['Required', 'Too short', 'Required']], ['mixed-blank', ['', 'Invalid']],
  ]) {
    pair('field', `errors-${name}`,
      `field_group().child(field_errors([${messages.map(m => `${JSON.stringify(m)}.to_owned()`).join(', ')}]))`,
      `<UI.FieldGroup><UI.FieldError errors={${JSON.stringify(messages.map(message => ({ message })))}}/></UI.FieldGroup>`)
  }
  pair('field', 'separator', `field_separator_with_content(None::<&str>)`, `<UI.FieldSeparator/>`)
  pair('field', 'separator-content', `field_separator_with_content(Some("or"))`, `<UI.FieldSeparator>or</UI.FieldSeparator>`)

  matrix('item', [['default', 'outline', 'muted'], sizes, ['default', 'icon', 'image']], (variant, size, media) => [
    `item_group().child((item()${set('variant', 'ItemVariant', variant)}${set('size', 'ItemSize', size)}.child((
      item_header().child("Recent"), item_media()${set('variant', 'ItemMediaVariant', media)}.child(${media === 'image' ? `html::img().attr("src", "${image}").attr("alt", "Portrait")` : 'html::span().child("AD")'}),
      item_content().child((item_title().child("Ada"), item_description().child("Maintainer"))),
      item_actions().child(html::button().child("Follow")), item_footer().child("Online"))),
      item_separator(), item().child(item_title().child("Bo"))))`,
    `<UI.ItemGroup><UI.Item${prop('variant', variant)}${prop('size', size)}><UI.ItemHeader>Recent</UI.ItemHeader><UI.ItemMedia${prop('variant', media)}>${media === 'image' ? `<img src="${image}" alt="Portrait"/>` : '<span>AD</span>'}</UI.ItemMedia><UI.ItemContent><UI.ItemTitle>Ada</UI.ItemTitle><UI.ItemDescription>Maintainer</UI.ItemDescription></UI.ItemContent><UI.ItemActions><button>Follow</button></UI.ItemActions><UI.ItemFooter>Online</UI.ItemFooter></UI.Item><UI.ItemSeparator/><UI.Item><UI.ItemTitle>Bo</UI.ItemTitle></UI.Item></UI.ItemGroup>`,
  ])

  pair('kbd', 'chord', `kbd_group().child((kbd().child("Ctrl"), "+", kbd().child("K")))`,
    `<UI.KbdGroup><UI.Kbd>Ctrl</UI.Kbd>+<UI.Kbd>K</UI.Kbd></UI.KbdGroup>`)
  pair('label', 'explicit', `html::div().child((label().attr("for", "name").child("Name"), html::input().id("name")))`,
    `<div><UI.Label htmlFor="name">Name</UI.Label><input id="name"/></div>`)
  pair('label', 'wrapping', `label().child(("Name", html::input().name("name")))`,
    `<UI.Label>Name<input name="name"/></UI.Label>`)

  matrix('marker', [['default', 'separator', 'border']], variant => [
    `marker()${set('variant', 'MarkerVariant', variant)}.child((marker_icon().child("*"), marker_content().child("Yesterday")))`,
    `<UI.Marker${prop('variant', variant)}><UI.MarkerIcon>*</UI.MarkerIcon><UI.MarkerContent>Yesterday</UI.MarkerContent></UI.Marker>`,
  ])
  matrix('message', [alignments], align => [
    `message_group().child(message()${set('align', 'MessageAlign', align)}.child((message_avatar().child("AD"),
      message_content().child((message_header().child("Ada"), html::p().child("Ready?"), message_footer().child("9:15"))))))`,
    `<UI.MessageGroup><UI.Message${prop('align', align)}><UI.MessageAvatar>AD</UI.MessageAvatar><UI.MessageContent><UI.MessageHeader>Ada</UI.MessageHeader><p>Ready?</p><UI.MessageFooter>9:15</UI.MessageFooter></UI.MessageContent></UI.Message></UI.MessageGroup>`,
  ])
  pair('skeleton', 'loading', `skeleton().attr("aria-label", "Loading profile")`, `<UI.Skeleton aria-label="Loading profile"/>`)

  // RAC synthesizes its header row; TableHead is a Column, not a child of TableRow.
  for (const populated of [false, true]) {
    pair('table', populated ? 'with-footer' : 'empty',
      `table_container().child(table().attr("aria-label", "Orders").child((
        table_header().child(html::tr().child((table_head().child("Order"), table_head().child("Cost")))),
        table_body()${populated ? '.child(table_row().child((table_cell().child("Tea"), table_cell().child("3"))))' : ''}${populated ? ', table_footer().child(table_row().child((table_cell().child("Total"), table_cell().child("3"))))' : ''})))`,
      `<UI.Table aria-label="Orders"><UI.TableHeader><UI.TableHead isRowHeader>Order</UI.TableHead><UI.TableHead>Cost</UI.TableHead></UI.TableHeader><UI.TableBody>${populated ? '<UI.TableRow><UI.TableCell>Tea</UI.TableCell><UI.TableCell>3</UI.TableCell></UI.TableRow>' : ''}</UI.TableBody>${populated ? '<UI.TableFooter><UI.TableRow><UI.TableCell>Total</UI.TableCell><UI.TableCell>3</UI.TableCell></UI.TableRow></UI.TableFooter>' : ''}</UI.Table>`)
  }
  pair('table', 'caption', `html::figure().child(table_figure_caption().child("Weekly orders"))`, `<figure><UI.TableCaption>Weekly orders</UI.TableCaption></figure>`)

  for (const disabled of [false, true]) for (const invalid of [false, true]) {
    pair('textarea', `${disabled ? 'disabled' : 'enabled'}-${invalid ? 'invalid' : 'valid'}`,
      `textarea().attr("aria-label", "Notes").name("notes").placeholder("Add a note")${disabled ? '.disabled(true)' : ''}${invalid ? '.attr("aria-invalid", "true")' : ''}`,
      `<UI.Textarea aria-label="Notes" name="notes" placeholder="Add a note"${disabled ? ' disabled' : ''}${invalid ? ' aria-invalid="true"' : ''}/>`)
  }
  const note = JSON.stringify('Line one\nLine two')
  pair('textarea', 'readonly-value', `textarea().attr("aria-label", "Notes").readonly(true).prop("value", ${note})`,
    `<UI.Textarea aria-label="Notes" readOnly defaultValue={${note}}/>`)
}
